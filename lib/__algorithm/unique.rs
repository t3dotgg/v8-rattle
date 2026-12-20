//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unique.h

use crate::lib::__algorithm::adjacent_find::{
    __adjacent_find_1e5e, __adjacent_find_6d2b, __adjacent_find_b1ab, __adjacent_find_dc6c,
    __adjacent_find_f32_ptr_f32_ptr_75e4, __adjacent_find_f64_ptr_f64_ptr_af4c, __adjacent_find_f7c0,
    __adjacent_find_u32_ptr_u32_ptr_1775, __adjacent_find_usize_ptr_eee4,
};
use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_usize_ptr, op_eq};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_f32_ptr, __wrap_iter_f64_ptr, __wrap_iter_i32_ptr, __wrap_iter_u32_ptr, op_eq___wrap_iter_f32_ptr_ref,
    op_eq___wrap_iter_f64_ptr_ref, op_eq___wrap_iter_i32_ptr_ref, op_eq___wrap_iter_u32_ptr_ref,
};
use crate::src::copies::lib::__utility::pair::{
    pair_1ffb, pair_5d0b, pair_90db, pair_95e3, pair_f32_ptr_f32_ptr, pair_f3c4, pair_f64_ptr_f64_ptr,
    pair_u32_ptr_u32_ptr, pair_usize_ptr_usize_ptr,
};

#[inline]
pub unsafe fn __unique_8cf7(mut __first: *mut f64, __last: *mut f64, __pred: *mut __equal_to) -> pair_f64_ptr_f64_ptr {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_f64_ptr_f64_ptr_af4c(__first, __last, *__pred, proj);
    if __first != __last {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        i = i.add(1);
        while {
            i = i.add(1);
            i
        } != __last
        {
            if !(*__pred).call_f64_f64(*__first, *i) {
                *{
                    __first = __first.add(1);
                    __first
                } = *_IterOps__ClassicAlgPolicy::__iter_move_f64_ptr_ref_0(i);
            }
        }
        __first = __first.add(1);
        return pair_f64_ptr_f64_ptr::new_f64_ptr_f64_ptr_0(__first, i);
    }
    pair_f64_ptr_f64_ptr::new_f64_ptr_ref_f64_ptr_ref_0(__first, __first)
}

#[inline]
pub unsafe fn __unique_a30d(mut __first: *mut f32, __last: *mut f32, __pred: *mut __equal_to) -> pair_f32_ptr_f32_ptr {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_f32_ptr_f32_ptr_75e4(__first, __last, *__pred, proj);
    if __first != __last {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        i = i.add(1);
        while {
            i = i.add(1);
            i
        } != __last
        {
            if !(*__pred).call_f32_f32(*__first, *i) {
                *{
                    __first = __first.add(1);
                    __first
                } = *_IterOps__ClassicAlgPolicy::__iter_move_f32_ptr_ref_0(i);
            }
        }
        __first = __first.add(1);
        return pair_f32_ptr_f32_ptr::new_f32_ptr_f32_ptr_0(__first, i);
    }
    pair_f32_ptr_f32_ptr::new_f32_ptr_ref_f32_ptr_ref_0(__first, __first)
}

#[inline]
pub unsafe fn __unique_299e(
    mut __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
    __pred: *mut __equal_to,
) -> pair_95e3 {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_dc6c(__first, __last, *__pred, proj);
    if !op_eq___wrap_iter_f64_ptr_ref(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter_f64_ptr::op_inc(&raw mut i);
        while !{
            let p_1 = __wrap_iter_f64_ptr::op_inc(&raw mut i) as *const __wrap_iter_f64_ptr;
            op_eq___wrap_iter_f64_ptr_ref(*p_1, __last)
        } {
            if !(*__pred).call_f64_f64(*__first.op_deref(), *i.op_deref()) {
                *(*__wrap_iter_f64_ptr::op_inc(&raw mut __first)).op_deref() =
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_f64_ptr_ref_0(i);
            }
        }
        __wrap_iter_f64_ptr::op_inc(&raw mut __first);
        return pair_95e3::new_5e47(__first, i);
    }
    pair_95e3::new_57d3(__first, __first)
}

#[inline]
pub unsafe fn __unique_fec4(
    mut __first: __wrap_iter_f32_ptr,
    __last: __wrap_iter_f32_ptr,
    __pred: *mut __equal_to,
) -> pair_1ffb {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_1e5e(__first, __last, *__pred, proj);
    if !op_eq___wrap_iter_f32_ptr_ref(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter_f32_ptr::op_inc(&raw mut i);
        while !{
            let p_1 = __wrap_iter_f32_ptr::op_inc(&raw mut i) as *const __wrap_iter_f32_ptr;
            op_eq___wrap_iter_f32_ptr_ref(*p_1, __last)
        } {
            if !(*__pred).call_f32_f32(*__first.op_deref(), *i.op_deref()) {
                *(*__wrap_iter_f32_ptr::op_inc(&raw mut __first)).op_deref() =
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_f32_ptr_ref_0(i);
            }
        }
        __wrap_iter_f32_ptr::op_inc(&raw mut __first);
        return pair_1ffb::new_c48c(__first, i);
    }
    pair_1ffb::new_2ded(__first, __first)
}

#[inline]
pub unsafe fn __unique_cb78(
    mut __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __pred: *mut __equal_to,
) -> pair_90db {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_6d2b(__first, __last, *__pred, proj);
    if !op_eq___wrap_iter_i32_ptr_ref(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter_i32_ptr::op_inc(&raw mut i);
        while !{
            let p_1 = __wrap_iter_i32_ptr::op_inc(&raw mut i) as *const __wrap_iter_i32_ptr;
            op_eq___wrap_iter_i32_ptr_ref(*p_1, __last)
        } {
            if !(*__pred).call_i32_i32(*__first.op_deref(), *i.op_deref()) {
                *(*__wrap_iter_i32_ptr::op_inc(&raw mut __first)).op_deref() =
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_i32_ptr_ref_0(i);
            }
        }
        __wrap_iter_i32_ptr::op_inc(&raw mut __first);
        return pair_90db::new_ffe9(__first, i);
    }
    pair_90db::new_47c3(__first, __first)
}

#[inline]
pub unsafe fn __unique_7eba(
    mut __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __pred: *mut __equal_to,
) -> pair_f3c4 {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_f7c0(__first, __last, *__pred, proj);
    if !op_eq___wrap_iter_u32_ptr_ref(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter_u32_ptr::op_inc(&raw mut i);
        while !{
            let p_1 = __wrap_iter_u32_ptr::op_inc(&raw mut i) as *const __wrap_iter_u32_ptr;
            op_eq___wrap_iter_u32_ptr_ref(*p_1, __last)
        } {
            if !(*__pred).call_u32_u32(*__first.op_deref(), *i.op_deref()) {
                *(*__wrap_iter_u32_ptr::op_inc(&raw mut __first)).op_deref() =
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_u32_ptr_ref_0(i);
            }
        }
        __wrap_iter_u32_ptr::op_inc(&raw mut __first);
        return pair_f3c4::new_3898(__first, i);
    }
    pair_f3c4::new_bb85(__first, __first)
}

#[inline]
pub unsafe fn __unique_2993(
    mut __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    __pred: *mut __equal_to,
) -> pair_5d0b {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_b1ab(__first, __last, *__pred, proj);
    if !op_eq(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter_usize_ptr::__Cr_op_inc_53a73(&raw mut i);
        while !{
            let p_1 = __wrap_iter_usize_ptr::__Cr_op_inc_53a73(&raw mut i) as *const __wrap_iter_usize_ptr;
            op_eq(*p_1, __last)
        } {
            if !(*__pred).call_usize_usize(*__first.__Cr_op_deref_const_74620(), *i.__Cr_op_deref_const_74620()) {
                *(*__wrap_iter_usize_ptr::__Cr_op_inc_53a73(&raw mut __first)).__Cr_op_deref_const_74620() =
                    *_IterOps__ClassicAlgPolicy::__iter_move___wrap_iter_usize_ptr_ref_0(i);
            }
        }
        __wrap_iter_usize_ptr::__Cr_op_inc_53a73(&raw mut __first);
        return pair_5d0b::new_525b(__first, i);
    }
    pair_5d0b::new_2dfc(__first, __first)
}

#[inline]
pub unsafe fn __unique_8242(mut __first: *mut u32, __last: *mut u32, __pred: *mut __equal_to) -> pair_u32_ptr_u32_ptr {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_u32_ptr_u32_ptr_1775(__first, __last, *__pred, proj);
    if __first != __last {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        i = i.add(1);
        while {
            i = i.add(1);
            i
        } != __last
        {
            if !(*__pred).call_u32_u32(*__first, *i) {
                *{
                    __first = __first.add(1);
                    __first
                } = *_IterOps__ClassicAlgPolicy::__iter_move_u32_ptr_ref_0(i);
            }
        }
        __first = __first.add(1);
        return pair_u32_ptr_u32_ptr::new_u32_ptr_u32_ptr_0(__first, i);
    }
    pair_u32_ptr_u32_ptr::new_u32_ptr_ref_u32_ptr_ref_0(__first, __first)
}

#[inline]
pub unsafe fn __unique_142d(
    mut __first: *mut usize,
    __last: *mut usize,
    __pred: *mut __equal_to,
) -> pair_usize_ptr_usize_ptr {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_usize_ptr_eee4(__first, __last, *__pred, proj);
    if __first != __last {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        i = i.add(1);
        while {
            i = i.add(1);
            i
        } != __last
        {
            if !(*__pred).call_usize_usize(*__first, *i) {
                *{
                    __first = __first.add(1);
                    __first
                } = *_IterOps__ClassicAlgPolicy::__iter_move_usize_ptr_ref_0(i);
            }
        }
        __first = __first.add(1);
        return pair_usize_ptr_usize_ptr::new_usize_ptr_usize_ptr_0(__first, i);
    }
    pair_usize_ptr_usize_ptr::new_usize_ptr_ref_usize_ptr_ref_0(__first, __first)
}

#[inline]
pub unsafe fn unique_f64_ptr___equal_to(__first: *mut f64, __last: *mut f64, mut __pred: __equal_to) -> *mut f64 {
    __unique_8cf7(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique_f32_ptr___equal_to(__first: *mut f32, __last: *mut f32, mut __pred: __equal_to) -> *mut f32 {
    __unique_a30d(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique___wrap_iter_f64_ptr___equal_to(
    __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
    mut __pred: __equal_to,
) -> __wrap_iter_f64_ptr {
    __unique_299e(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique___wrap_iter_f32_ptr___equal_to(
    __first: __wrap_iter_f32_ptr,
    __last: __wrap_iter_f32_ptr,
    mut __pred: __equal_to,
) -> __wrap_iter_f32_ptr {
    __unique_fec4(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique___wrap_iter_i32_ptr___equal_to(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    mut __pred: __equal_to,
) -> __wrap_iter_i32_ptr {
    __unique_cb78(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique___wrap_iter_u32_ptr___equal_to(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    mut __pred: __equal_to,
) -> __wrap_iter_u32_ptr {
    __unique_7eba(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique___wrap_iter_usize_ptr___equal_to(
    __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    mut __pred: __equal_to,
) -> __wrap_iter_usize_ptr {
    __unique_2993(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique_u32_ptr___equal_to(__first: *mut u32, __last: *mut u32, mut __pred: __equal_to) -> *mut u32 {
    __unique_8242(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique_usize_ptr___equal_to(
    __first: *mut usize,
    __last: *mut usize,
    mut __pred: __equal_to,
) -> *mut usize {
    __unique_142d(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique_f64_ptr(__first: *mut f64, __last: *mut f64) -> *mut f64 {
    unique_f64_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique_f32_ptr(__first: *mut f32, __last: *mut f32) -> *mut f32 {
    unique_f32_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique___wrap_iter_f64_ptr(
    __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
) -> __wrap_iter_f64_ptr {
    unique___wrap_iter_f64_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique___wrap_iter_f32_ptr(
    __first: __wrap_iter_f32_ptr,
    __last: __wrap_iter_f32_ptr,
) -> __wrap_iter_f32_ptr {
    unique___wrap_iter_f32_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique___wrap_iter_i32_ptr(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
) -> __wrap_iter_i32_ptr {
    unique___wrap_iter_i32_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique___wrap_iter_u32_ptr(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
) -> __wrap_iter_u32_ptr {
    unique___wrap_iter_u32_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique___wrap_iter_usize_ptr(
    __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
) -> __wrap_iter_usize_ptr {
    unique___wrap_iter_usize_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique_u32_ptr(__first: *mut u32, __last: *mut u32) -> *mut u32 {
    unique_u32_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique_usize_ptr(__first: *mut usize, __last: *mut usize) -> *mut usize {
    unique_usize_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}
