//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/reverse.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6};
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__iterator::wrap_iter::{__Cr_op_cmp_T_T_200_76589, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::string::basic_string;

#[inline]
pub unsafe fn __reverse_impl_a568(
    mut __first: __wrap_iter<*mut basic_string<i8>>,
    mut __last: __wrap_iter<*mut basic_string<i8>>,
    p3: random_access_iterator_tag,
) {
    if !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(
            {
                let p_2 = __wrap_iter::<*mut basic_string<i8>>::__Cr_op_dec_62b7f(&raw mut __last)
                    as *const __wrap_iter<*mut basic_string<i8>>;
                __Cr_op_cmp_T_T_200_76589::<basic_string<i8>>(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap___wrap_iter_string_ptr_ref(__first, __last);
            __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse_5cef(__first: __wrap_iter<*mut basic_string<i8>>, __last: __wrap_iter<*mut basic_string<i8>>) {
    __reverse_impl_a568(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn reverse___wrap_iter_string_ptr(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
) {
    __reverse_5cef(__first, __last);
}
