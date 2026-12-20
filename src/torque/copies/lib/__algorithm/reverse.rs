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
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_AggregateType_ptr_ptr, __wrap_iter_Item_ptr_ptr, op_cmp_AggregateType_ptr_ptr, op_cmp_Item_ptr_ptr,
    op_cmp_string_ptr, op_eq___wrap_iter_AggregateType_ptr_ptr_ref, op_eq___wrap_iter_Item_ptr_ptr_ref,
    op_eq___wrap_iter_string_ptr_ref,
};

#[inline]
pub unsafe fn __reverse_impl_07a2(
    mut __first: __wrap_iter_AggregateType_ptr_ptr,
    mut __last: __wrap_iter_AggregateType_ptr_ptr,
    p3: random_access_iterator_tag,
) {
    if !op_eq___wrap_iter_AggregateType_ptr_ptr_ref(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(
            {
                let p_2 = __wrap_iter_AggregateType_ptr_ptr::op_dec(&raw mut __last)
                    as *const __wrap_iter_AggregateType_ptr_ptr;
                op_cmp_AggregateType_ptr_ptr(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_75be(__first, __last);
            __wrap_iter_AggregateType_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_0a47(
    mut __first: __wrap_iter_Item_ptr_ptr,
    mut __last: __wrap_iter_Item_ptr_ptr,
    p3: random_access_iterator_tag,
) {
    if !op_eq___wrap_iter_Item_ptr_ptr_ref(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(
            {
                let p_2 = __wrap_iter_Item_ptr_ptr::op_dec(&raw mut __last) as *const __wrap_iter_Item_ptr_ptr;
                op_cmp_Item_ptr_ptr(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_cba1(__first, __last);
            __wrap_iter_Item_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse_impl_a568(
    mut __first: __wrap_iter_string_ptr,
    mut __last: __wrap_iter_string_ptr,
    p3: random_access_iterator_tag,
) {
    if !op_eq___wrap_iter_string_ptr_ref(__first, __last) {
        while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(
            {
                let p_2 = __wrap_iter_string_ptr::__Cr_op_dec_08a78(&raw mut __last) as *const __wrap_iter_string_ptr;
                op_cmp_string_ptr(__first, *p_2)
            },
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            _IterOps__ClassicAlgPolicy::iter_swap_bd62(__first, __last);
            __wrap_iter_string_ptr::__Cr_op_inc_5d77f(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse_1035(__first: __wrap_iter_AggregateType_ptr_ptr, __last: __wrap_iter_AggregateType_ptr_ptr) {
    __reverse_impl_07a2(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_27cf(__first: __wrap_iter_Item_ptr_ptr, __last: __wrap_iter_Item_ptr_ptr) {
    __reverse_impl_0a47(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn __reverse_5cef(__first: __wrap_iter_string_ptr, __last: __wrap_iter_string_ptr) {
    __reverse_impl_a568(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn reverse_0a9b(__first: __wrap_iter_AggregateType_ptr_ptr, __last: __wrap_iter_AggregateType_ptr_ptr) {
    __reverse_1035(__first, __last);
}

#[inline]
pub unsafe fn reverse___wrap_iter_Item_ptr_ptr(__first: __wrap_iter_Item_ptr_ptr, __last: __wrap_iter_Item_ptr_ptr) {
    __reverse_27cf(__first, __last);
}

#[inline]
pub unsafe fn reverse___wrap_iter_string_ptr(__first: __wrap_iter_string_ptr, __last: __wrap_iter_string_ptr) {
    __reverse_5cef(__first, __last);
}
