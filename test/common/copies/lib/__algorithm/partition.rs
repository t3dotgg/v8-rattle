//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/partition.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::{bidirectional_iterator_tag, random_access_iterator_tag};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_a803};
use crate::lib::string::basic_string;

#[inline]
pub unsafe fn __partition_impl_fn_ref_50c9(
    mut __first: __wrap_iter<*mut basic_string<i8>>,
    __sentinel: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut Option<unsafe fn(*const basic_string<i8>) -> bool>,
    p4: bidirectional_iterator_tag,
) -> pair_a803 {
    let original_last = _IterOps__ClassicAlgPolicy::next::<__wrap_iter<*mut basic_string<i8>>>(__first, __sentinel);
    let mut last = original_last;
    loop {
        loop {
            if __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(__first, last) {
                return __Cr_make_pair_T_T_525_9be21::<
                    __wrap_iter<*mut basic_string<i8>>,
                    __wrap_iter<*mut basic_string<i8>>,
                >(__first, original_last);
            }
            if !rt::known(*__pred)(__first.op_deref()) {
                break;
            }
            __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first);
        }
        loop {
            let p_2 = __wrap_iter::<*mut basic_string<i8>>::__Cr_op_dec_62b7f(&raw mut last)
                as *const __wrap_iter<*mut basic_string<i8>>;
            if __Cr_op_eq_T_T_bc68b::<basic_string<i8>>(__first, *p_2) {
                return __Cr_make_pair_T_T_525_9be21::<
                    __wrap_iter<*mut basic_string<i8>>,
                    __wrap_iter<*mut basic_string<i8>>,
                >(__first, original_last);
            }
            if rt::known(*__pred)(last.op_deref()) {
                break;
            }
        }
        _IterOps__ClassicAlgPolicy::iter_swap___wrap_iter_string_ptr_ref(__first, last);
        __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __partition_faae(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut Option<unsafe fn(*const basic_string<i8>) -> bool>,
    __iter_category: random_access_iterator_tag,
) -> pair_a803 {
    __partition_impl_fn_ref_50c9(__first, __last, __pred, bidirectional_iterator_tag { _empty: 0 })
}

#[inline]
pub unsafe fn partition___wrap_iter_string_ptr_fn(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    mut __pred: Option<unsafe fn(*const basic_string<i8>) -> bool>,
) -> __wrap_iter<*mut basic_string<i8>> {
    let result = __partition_faae(__first, __last, &raw mut __pred, rt::zeroed!(random_access_iterator_tag));
    result.first
}
