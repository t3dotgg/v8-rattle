//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/reverse.h

use crate::experimental::redline::core_::builder::Variable;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__iterator::wrap_iter::{__Cr_op_cmp_T_T_200_76589, __Cr_op_eq_T_T_bc68b, __wrap_iter};

#[inline]
pub unsafe fn __reverse_impl_98c9(
    mut __first: __wrap_iter<*mut Variable>,
    mut __last: __wrap_iter<*mut Variable>,
    p3: random_access_iterator_tag,
) {
    if !__Cr_op_eq_T_T_bc68b::<Variable>(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            {
                let p_2 = __wrap_iter::<*mut Variable>::__Cr_op_dec_62b7f(&raw mut __last)
                    as *const __wrap_iter<*mut Variable>;
                __Cr_op_cmp_T_T_200_76589::<Variable>(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_290b(__first, __last);
            __wrap_iter::<*mut Variable>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse_5769(__first: __wrap_iter<*mut Variable>, __last: __wrap_iter<*mut Variable>) {
    __reverse_impl_98c9(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn reverse___wrap_iter_Variable_ptr(
    __first: __wrap_iter<*mut Variable>,
    __last: __wrap_iter<*mut Variable>,
) {
    __reverse_5769(__first, __last);
}
