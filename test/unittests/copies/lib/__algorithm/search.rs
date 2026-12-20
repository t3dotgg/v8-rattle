// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/search.h

use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, op_eq___wrap_iter_const_i8_ptr_ref};
use crate::lib::__type_traits::invoke::__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_8addc,
    __wrap_iter_const_i32_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr, op_eq___wrap_iter_const_i32_ptr_ref,
    op_eq___wrap_iter_const_u8_ptr_ref, op_eq___wrap_iter_u8_ptr_ref, op_sub_const_i32_ptr, op_sub_const_i8_ptr,
    op_sub_const_u16_ptr, op_sub_const_u8_ptr, op_sub_u8_ptr,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___equal_to_ref_i8_ref_i8_ref___equal_to_ref_i8_ref_i8_ref_88_98e07,
    __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238,
    __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae,
    __Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef,
    __Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_f37ee, __invoke___equal_to_ref_u16_ref_u16_ref,
};
use crate::src::copies::lib::__utility::pair::pair_6dbd;
use crate::test_::common::copies::lib::__utility::pair::{make_pair_6728, make_pair_e286};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke___equal_to_ref_u8_ref_u8_ref___equal_to_ref_u8_ref_u8_ref_88_66bbc,
    __Cr___invoke___equal_to_ref_u8_ref_u8_ref___equal_to_ref_u8_ref_u8_ref_88_697ad,
    __invoke___equal_to_ref_i32_ref_i32_ref,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    make_pair_361b, make_pair_6101, make_pair_6961, make_pair_8cef, make_pair_9ce4, make_pair_a822, make_pair_e36d,
    make_pair_ea85, pair_8ac1, pair_dae1, pair_e701, pair_e85d,
};

#[inline]
pub unsafe fn __search_random_access_impl_2948(
    mut __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *const i8,
    __last2: *const i8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    __size1: isize,
    __size2: isize,
) -> pair_6dbd {
    let s: __wrap_iter_const_i8_ptr = __first1.op_add(__size1).op_sub(__size2.wrapping_sub(1));
    loop {
        loop {
            if op_eq___wrap_iter_const_i8_ptr_ref(__first1, s) {
                _IterOps__ClassicAlgPolicy::__advance_to___wrap_iter_const_i8_ptr(&raw mut __first1, __last1);
                return make_pair_e286(__first1, __first1);
            }
            if __Cr___invoke___equal_to_ref_i8_ref_i8_ref___equal_to_ref_i8_ref_i8_ref_88_98e07(
                *__pred,
                *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(
                    *__proj1,
                    __first1.__Cr_op_deref_const_ec9da(),
                ),
                *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(*__proj2, __first2),
            ) {
                break;
            }
            __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            m2 = m2.add(1);
            if m2 == __last2 {
                return make_pair_6728(__first1, __first1.op_add(__size2));
            }
            __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut m1);
            if !__Cr___invoke___equal_to_ref_i8_ref_i8_ref___equal_to_ref_i8_ref_i8_ref_88_98e07(
                *__pred,
                *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(
                    *__proj1,
                    m1.__Cr_op_deref_const_ec9da(),
                ),
                *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(*__proj2, m2),
            ) {
                __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_random_access_impl_fd7f(
    mut __first1: __wrap_iter_const_i32_ptr,
    __last1: __wrap_iter_const_i32_ptr,
    __first2: *const i32,
    __last2: *const i32,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    __size1: isize,
    __size2: isize,
) -> pair_dae1 {
    let s: __wrap_iter_const_i32_ptr = __first1.op_add(__size1).op_sub(__size2.wrapping_sub(1));
    loop {
        loop {
            if op_eq___wrap_iter_const_i32_ptr_ref(__first1, s) {
                _IterOps__ClassicAlgPolicy::__advance_to___wrap_iter_const_i32_ptr(&raw mut __first1, __last1);
                return make_pair_9ce4(__first1, __first1);
            }
            if __invoke___equal_to_ref_i32_ref_i32_ref(
                *__pred,
                *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(*__proj1, __first1.op_deref()),
                *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(*__proj2, __first2),
            ) {
                break;
            }
            __wrap_iter_const_i32_ptr::op_inc(&raw mut __first1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            m2 = m2.add(1);
            if m2 == __last2 {
                return make_pair_8cef(__first1, __first1.op_add(__size2));
            }
            __wrap_iter_const_i32_ptr::op_inc(&raw mut m1);
            if !__invoke___equal_to_ref_i32_ref_i32_ref(
                *__pred,
                *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(*__proj1, m1.op_deref()),
                *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(*__proj2, m2),
            ) {
                __wrap_iter_const_i32_ptr::op_inc(&raw mut __first1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_random_access_impl_b9b3(
    mut __first1: __wrap_iter_const_u8_ptr,
    __last1: __wrap_iter_const_u8_ptr,
    __first2: *const u8,
    __last2: *const u8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    __size1: isize,
    __size2: isize,
) -> pair_8ac1 {
    let s: __wrap_iter_const_u8_ptr = __first1.op_add(__size1).op_sub(__size2.wrapping_sub(1));
    loop {
        loop {
            if op_eq___wrap_iter_const_u8_ptr_ref(__first1, s) {
                _IterOps__ClassicAlgPolicy::__advance_to___wrap_iter_const_u8_ptr(&raw mut __first1, __last1);
                return make_pair_6101(__first1, __first1);
            }
            if __Cr___invoke___equal_to_ref_u8_ref_u8_ref___equal_to_ref_u8_ref_u8_ref_88_697ad(
                *__pred,
                *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj1, __first1.op_deref()),
                *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj2, __first2),
            ) {
                break;
            }
            __wrap_iter_const_u8_ptr::op_inc(&raw mut __first1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            m2 = m2.add(1);
            if m2 == __last2 {
                return make_pair_ea85(__first1, __first1.op_add(__size2));
            }
            __wrap_iter_const_u8_ptr::op_inc(&raw mut m1);
            if !__Cr___invoke___equal_to_ref_u8_ref_u8_ref___equal_to_ref_u8_ref_u8_ref_88_697ad(
                *__pred,
                *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj1, m1.op_deref()),
                *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj2, m2),
            ) {
                __wrap_iter_const_u8_ptr::op_inc(&raw mut __first1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_random_access_impl_6e0c(
    mut __first1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __first2: *const u16,
    __last2: *const u16,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    __size1: isize,
    __size2: isize,
) -> pair_e701 {
    let s: __Cr___wrap_iter_const_u16_ptr_b8fd7 = __first1.op_add(__size1).op_sub(__size2.wrapping_sub(1));
    loop {
        loop {
            if __Cr_op_eq___wrap_iter_const_u16_ptr_ref___wrap_iter_const_8addc(__first1, s) {
                _IterOps__ClassicAlgPolicy::__advance_to___wrap_iter_const_u16_ptr(&raw mut __first1, __last1);
                return make_pair_e36d(__first1, __first1);
            }
            if __invoke___equal_to_ref_u16_ref_u16_ref(
                *__pred,
                *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj1, __first1.op_deref()),
                *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj2, __first2),
            ) {
                break;
            }
            __Cr___wrap_iter_const_u16_ptr_b8fd7::op_inc(&raw mut __first1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            m2 = m2.add(1);
            if m2 == __last2 {
                return make_pair_a822(__first1, __first1.op_add(__size2));
            }
            __Cr___wrap_iter_const_u16_ptr_b8fd7::op_inc(&raw mut m1);
            if !__invoke___equal_to_ref_u16_ref_u16_ref(
                *__pred,
                *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj1, m1.op_deref()),
                *__Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(*__proj2, m2),
            ) {
                __Cr___wrap_iter_const_u16_ptr_b8fd7::op_inc(&raw mut __first1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_random_access_impl_64b1(
    mut __first1: __wrap_iter_u8_ptr,
    __last1: __wrap_iter_u8_ptr,
    __first2: __wrap_iter_u8_ptr,
    __last2: __wrap_iter_u8_ptr,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    __size1: isize,
    __size2: isize,
) -> pair_e85d {
    let s: __wrap_iter_u8_ptr = __first1.op_add(__size1).op_sub(__size2.wrapping_sub(1));
    loop {
        loop {
            if op_eq___wrap_iter_u8_ptr_ref(__first1, s) {
                _IterOps__ClassicAlgPolicy::__advance_to___wrap_iter_u8_ptr(&raw mut __first1, __last1);
                return make_pair_6961(__first1, __first1);
            }
            if __Cr___invoke___equal_to_ref_u8_ref_u8_ref___equal_to_ref_u8_ref_u8_ref_88_66bbc(
                *__pred,
                *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_f37ee(*__proj1, __first1.op_deref()),
                *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_f37ee(*__proj2, __first2.op_deref()),
            ) {
                break;
            }
            __wrap_iter_u8_ptr::op_inc(&raw mut __first1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            let p_1 = __wrap_iter_u8_ptr::op_inc(&raw mut m2) as *const __wrap_iter_u8_ptr;
            if op_eq___wrap_iter_u8_ptr_ref(*p_1, __last2) {
                return make_pair_361b(__first1, __first1.op_add(__size2));
            }
            __wrap_iter_u8_ptr::op_inc(&raw mut m1);
            if !__Cr___invoke___equal_to_ref_u8_ref_u8_ref___equal_to_ref_u8_ref_u8_ref_88_66bbc(
                *__pred,
                *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_f37ee(*__proj1, m1.op_deref()),
                *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_f37ee(*__proj2, m2.op_deref()),
            ) {
                __wrap_iter_u8_ptr::op_inc(&raw mut __first1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_impl_e23e(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *const i8,
    __last2: *const i8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> pair_6dbd {
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return make_pair_e286(__first1, __first1);
    }
    let size1 = op_sub_const_i8_ptr(__last1, __first1);
    if size1 < size2 {
        return make_pair_e286(__last1, __last1);
    }
    __search_random_access_impl_2948(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[inline]
pub unsafe fn __search_impl_72b6(
    __first1: __wrap_iter_const_i32_ptr,
    __last1: __wrap_iter_const_i32_ptr,
    __first2: *const i32,
    __last2: *const i32,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> pair_dae1 {
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return make_pair_9ce4(__first1, __first1);
    }
    let size1 = op_sub_const_i32_ptr(__last1, __first1);
    if size1 < size2 {
        return make_pair_9ce4(__last1, __last1);
    }
    __search_random_access_impl_fd7f(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[inline]
pub unsafe fn __search_impl_2c74(
    __first1: __wrap_iter_const_u8_ptr,
    __last1: __wrap_iter_const_u8_ptr,
    __first2: *const u8,
    __last2: *const u8,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> pair_8ac1 {
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return make_pair_6101(__first1, __first1);
    }
    let size1 = op_sub_const_u8_ptr(__last1, __first1);
    if size1 < size2 {
        return make_pair_6101(__last1, __last1);
    }
    __search_random_access_impl_b9b3(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[inline]
pub unsafe fn __search_impl_f6d3(
    __first1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __first2: *const u16,
    __last2: *const u16,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> pair_e701 {
    let size2: isize = rt::ptr_diff(__last2, __first2);
    if size2 == 0 {
        return make_pair_e36d(__first1, __first1);
    }
    let size1 = op_sub_const_u16_ptr(__last1, __first1);
    if size1 < size2 {
        return make_pair_e36d(__last1, __last1);
    }
    __search_random_access_impl_6e0c(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[inline]
pub unsafe fn __search_impl_8dbd(
    __first1: __wrap_iter_u8_ptr,
    __last1: __wrap_iter_u8_ptr,
    __first2: __wrap_iter_u8_ptr,
    __last2: __wrap_iter_u8_ptr,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> pair_e85d {
    let size2 = op_sub_u8_ptr(__last2, __first2);
    if size2 == 0 {
        return make_pair_6961(__first1, __first1);
    }
    let size1 = op_sub_u8_ptr(__last1, __first1);
    if size1 < size2 {
        return make_pair_6961(__last1, __last1);
    }
    __search_random_access_impl_64b1(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

#[inline]
pub unsafe fn search_d1ca(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *const i8,
    __last2: *const i8,
    mut __pred: __equal_to,
) -> __wrap_iter_const_i8_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __search_impl_e23e(__first1, __last1, __first2, __last2, &raw mut __pred, &raw mut proj, &raw mut proj).first
}

#[inline]
pub unsafe fn search_9de6(
    __first1: __wrap_iter_const_i32_ptr,
    __last1: __wrap_iter_const_i32_ptr,
    __first2: *const i32,
    __last2: *const i32,
    mut __pred: __equal_to,
) -> __wrap_iter_const_i32_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __search_impl_72b6(__first1, __last1, __first2, __last2, &raw mut __pred, &raw mut proj, &raw mut proj).first
}

#[inline]
pub unsafe fn search_afd4(
    __first1: __wrap_iter_const_u8_ptr,
    __last1: __wrap_iter_const_u8_ptr,
    __first2: *const u8,
    __last2: *const u8,
    mut __pred: __equal_to,
) -> __wrap_iter_const_u8_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __search_impl_2c74(__first1, __last1, __first2, __last2, &raw mut __pred, &raw mut proj, &raw mut proj).first
}

#[inline]
pub unsafe fn search_9cd0(
    __first1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __first2: *const u16,
    __last2: *const u16,
    mut __pred: __equal_to,
) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    let mut proj: __identity = rt::zeroed!(__identity);
    __search_impl_f6d3(__first1, __last1, __first2, __last2, &raw mut __pred, &raw mut proj, &raw mut proj).first
}

#[inline]
pub unsafe fn search_2ecc(
    __first1: __wrap_iter_u8_ptr,
    __last1: __wrap_iter_u8_ptr,
    __first2: __wrap_iter_u8_ptr,
    __last2: __wrap_iter_u8_ptr,
    mut __pred: __equal_to,
) -> __wrap_iter_u8_ptr {
    let mut proj: __identity = rt::zeroed!(__identity);
    __search_impl_8dbd(__first1, __last1, __first2, __last2, &raw mut __pred, &raw mut proj, &raw mut proj).first
}

#[inline]
pub unsafe fn search_554e(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *const i8,
    __last2: *const i8,
) -> __wrap_iter_const_i8_ptr {
    search_d1ca(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn search_c547(
    __first1: __wrap_iter_const_i32_ptr,
    __last1: __wrap_iter_const_i32_ptr,
    __first2: *const i32,
    __last2: *const i32,
) -> __wrap_iter_const_i32_ptr {
    search_9de6(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn search_295e(
    __first1: __wrap_iter_const_u8_ptr,
    __last1: __wrap_iter_const_u8_ptr,
    __first2: *const u8,
    __last2: *const u8,
) -> __wrap_iter_const_u8_ptr {
    search_afd4(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn search_d87c(
    __first1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __first2: *const u16,
    __last2: *const u16,
) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    search_9cd0(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn search_b35c(
    __first1: __wrap_iter_u8_ptr,
    __last1: __wrap_iter_u8_ptr,
    __first2: __wrap_iter_u8_ptr,
    __last2: __wrap_iter_u8_ptr,
) -> __wrap_iter_u8_ptr {
    search_2ecc(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
