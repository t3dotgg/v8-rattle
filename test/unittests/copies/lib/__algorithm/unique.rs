//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unique.h

use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__utility::pair::{pair_a803, pair_afad};
use crate::lib::string::basic_string;
use crate::test_::unittests::copies::lib::__algorithm::adjacent_find::{__adjacent_find_5070, __adjacent_find_52a8};

// unique

#[inline]
pub unsafe fn __unique_85c2(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __pred: *mut __equal_to,
) -> pair_afad {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_52a8(__first, __last, *__pred, proj);
    if !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut i);
        while !__Cr_op_eq_T_T_bc68b::<i8>(*__wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut i), __last) {
            if !(*__pred).call_i8_i8(*__first.op_deref(), *i.op_deref()) {
                *(*__wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first)).op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<i8>(i);
            }
        }
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        return pair_afad::__Cr_new_T_T_155_a811d(__first, i);
    }
    pair_afad::__Cr_new_T_T_155_a811d(__first, __first)
}

#[inline]
pub unsafe fn __unique_cbb2(
    mut __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut __equal_to,
) -> pair_a803 {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_5070(__first, __last, *__pred, proj);
    if !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut i);
        while !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(
            *__wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut i),
            __last,
        ) {
            if !(*__pred).call_string_string(__first.op_deref(), i.op_deref()) {
                let a_3 = _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<basic_string<i8>>(i);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                    (*__wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first)).op_deref(),
                    a_3,
                );
            }
        }
        __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first);
        return pair_a803::__Cr_new_T_T_155_a811d(__first, i);
    }
    pair_a803::__Cr_new_T_T_155_a811d(__first, __first)
}

#[inline]
pub unsafe fn unique___wrap_iter_i8_ptr___equal_to(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __pred: __equal_to,
) -> __wrap_iter<*mut i8> {
    __unique_85c2(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique_77a1(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    mut __pred: __equal_to,
) -> __wrap_iter<*mut basic_string<i8>> {
    __unique_cbb2(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique___wrap_iter_i8_ptr(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
) -> __wrap_iter<*mut i8> {
    unique___wrap_iter_i8_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique___wrap_iter_string_ptr(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
) -> __wrap_iter<*mut basic_string<i8>> {
    unique_77a1(__first, __last, rt::zeroed!(__equal_to))
}
