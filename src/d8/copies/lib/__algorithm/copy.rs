//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::{__in_out_result_e94b, __in_out_result_string_ptr_a778};
use crate::lib::__iterator::ostream_iterator::ostream_iterator_string;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::string::basic_string;
use crate::src::d8::copies::lib::__algorithm::copy_move_common::__copy_move_unwrap_iters___copy_impl_c0b1;

impl __copy_impl {
    #[inline]
    pub unsafe fn call_string_ptr_199e(
        self,
        mut __first: *mut basic_string<i8>,
        __last: *mut basic_string<i8>,
        mut __result: ostream_iterator_string,
    ) -> __in_out_result_string_ptr_a778 {
        while __first != __last {
            ostream_iterator_string::op_assign(ostream_iterator_string::op_deref(&raw mut __result), __first);
            __first = __first.add(1);
        }
        __in_out_result_string_ptr_a778 { __in_: __first, __out_: __result }
    }
}

#[inline]
pub unsafe fn __copy_a782(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __result: ostream_iterator_string,
) -> __in_out_result_e94b {
    __copy_move_unwrap_iters___copy_impl_c0b1(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_7d9c(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __result: ostream_iterator_string,
) -> ostream_iterator_string {
    __copy_a782(__first, __last, __result).__out_
}
