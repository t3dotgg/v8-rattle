//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters___copy_impl_0a66, __copy_move_unwrap_iters___copy_impl_3c81,
    __copy_move_unwrap_iters___copy_impl_40bf, __copy_move_unwrap_iters___copy_impl_6ed9,
    __copy_move_unwrap_iters___copy_impl_acc2, __copy_move_unwrap_iters___copy_impl_aedb,
    __copy_move_unwrap_iters___copy_impl_c1b7, __copy_move_unwrap_iters___copy_impl_f8b7,
};
use crate::experimental::redline::core_::environment::{BuiltinGlobal, BuiltinType};
use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_1cd5, __in_out_result_2bee, __in_out_result_8004, __in_out_result_95f1,
    __in_out_result_const_string_view_ptr_string_ptr,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_const_string_view_ptr};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;

impl __copy_impl {
    #[inline]
    pub unsafe fn call_5230(
        self,
        mut __first: *const BuiltinGlobal,
        __last: *const BuiltinGlobal,
        mut __result: *mut BuiltinGlobal,
    ) -> __in_out_result<*const BuiltinGlobal, *mut BuiltinGlobal> {
        while __first != __last {
            BuiltinGlobal::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const BuiltinGlobal, *mut BuiltinGlobal> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_4330(
        self,
        mut __first: *const BuiltinType,
        __last: *const BuiltinType,
        mut __result: *mut BuiltinType,
    ) -> __in_out_result<*const BuiltinType, *mut BuiltinType> {
        while __first != __last {
            BuiltinType::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const BuiltinType, *mut BuiltinType> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_d6bf(
        self,
        mut __first: *const JsonValue,
        __last: *const JsonValue,
        mut __result: *mut JsonValue,
    ) -> __in_out_result<*const JsonValue, *mut JsonValue> {
        while __first != __last {
            JsonValue::redline_op_assign_JsonValue_ref_4cc56(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const JsonValue, *mut JsonValue> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_2d7e(
        self,
        mut __first: *const pair<string, JsonValue>,
        __last: *const pair<string, JsonValue>,
        mut __result: *mut pair<string, JsonValue>,
    ) -> __in_out_result_2bee {
        while __first != __last {
            pair::<string, JsonValue>::op_assign_pair_string_JsonValue_ref(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_2bee { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_e623(
        self,
        mut __first: *const pair<string, string>,
        __last: *const pair<string, string>,
        mut __result: *mut pair<string, string>,
    ) -> __in_out_result_1cd5 {
        while __first != __last {
            pair::<string, string>::__Cr_op_assign_pair_string_string_ref_21d8c(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_1cd5 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_86b3(
        self,
        mut __first: *const basic_string_view<i8, char_traits_i8>,
        __last: *const basic_string_view<i8, char_traits_i8>,
        mut __result: *mut string,
    ) -> __in_out_result_const_string_view_ptr_string_ptr {
        while __first != __last {
            string::op_assign_string_view_0(__result, *__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_const_string_view_ptr_string_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_string_ptr_3f00(
        self,
        mut __first: *mut string,
        __last: *mut string,
        mut __result: *mut string,
    ) -> __in_out_result<*mut string, *mut string> {
        while __first != __last {
            string::__Cr_op_assign_string_ref_d0e05(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut string, *mut string> { __in_: __first, __out_: __result }
    }
}

#[inline]
pub unsafe fn __copy_9a3a(
    __first: *const BuiltinGlobal,
    __last: *const BuiltinGlobal,
    __result: *mut BuiltinGlobal,
) -> __in_out_result<*const BuiltinGlobal, *mut BuiltinGlobal> {
    __copy_move_unwrap_iters___copy_impl_3c81(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_e38b(
    __first: *const BuiltinType,
    __last: *const BuiltinType,
    __result: *mut BuiltinType,
) -> __in_out_result<*const BuiltinType, *mut BuiltinType> {
    __copy_move_unwrap_iters___copy_impl_aedb(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a80d(
    __first: *const JsonValue,
    __last: *const JsonValue,
    __result: *mut JsonValue,
) -> __in_out_result<*const JsonValue, *mut JsonValue> {
    __copy_move_unwrap_iters___copy_impl_acc2(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_aaaa(
    __first: *const pair<string, JsonValue>,
    __last: *const pair<string, JsonValue>,
    __result: *mut pair<string, JsonValue>,
) -> __in_out_result_2bee {
    __copy_move_unwrap_iters___copy_impl_c1b7(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_018e(
    __first: *const pair<string, string>,
    __last: *const pair<string, string>,
    __result: *mut pair<string, string>,
) -> __in_out_result_1cd5 {
    __copy_move_unwrap_iters___copy_impl_0a66(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d8ed(
    __first: __wrap_iter<*const string>,
    __last: __wrap_iter<*const string>,
    __result: *mut string,
) -> __in_out_result_8004 {
    __copy_move_unwrap_iters___copy_impl_6ed9(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_41ee(
    __first: __wrap_iter_const_string_view_ptr,
    __last: __wrap_iter_const_string_view_ptr,
    __result: *mut string,
) -> __in_out_result<__wrap_iter_const_string_view_ptr, *mut string> {
    __copy_move_unwrap_iters___copy_impl_f8b7(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_68e0(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __result: *mut string,
) -> __in_out_result_95f1 {
    __copy_move_unwrap_iters___copy_impl_40bf(__first, __last, __result)
}
