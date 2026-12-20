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
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__utility::pair::{pair, pair_1ffb, pair_5d0b, pair_90db, pair_95e3, pair_f3c4};

#[inline]
pub unsafe fn __unique_8cf7(
    mut __first: *mut f64,
    __last: *mut f64,
    __pred: *mut __equal_to,
) -> pair<*mut f64, *mut f64> {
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
                } = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f64>(i);
            }
        }
        __first = __first.add(1);
        return pair::<*mut f64, *mut f64>::__Cr_new_T_T_155_a811d(__first, i);
    }
    pair::<*mut f64, *mut f64>::__Cr_new_T_T_155_a811d(__first, __first)
}

#[inline]
pub unsafe fn __unique_a30d(
    mut __first: *mut f32,
    __last: *mut f32,
    __pred: *mut __equal_to,
) -> pair<*mut f32, *mut f32> {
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
                } = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<f32>(i);
            }
        }
        __first = __first.add(1);
        return pair::<*mut f32, *mut f32>::__Cr_new_T_T_155_a811d(__first, i);
    }
    pair::<*mut f32, *mut f32>::__Cr_new_T_T_155_a811d(__first, __first)
}

#[inline]
pub unsafe fn __unique_299e(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __pred: *mut __equal_to,
) -> pair_95e3 {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_dc6c(__first, __last, *__pred, proj);
    if !__Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i);
        while !{
            let p_1 = __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f64>;
            __Cr_op_eq_T_T_bc68b::<f64>(*p_1, __last)
        } {
            if !(*__pred).call_f64_f64(*__first.op_deref(), *i.op_deref()) {
                *(*__wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __first)).op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<f64>(i);
            }
        }
        __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut __first);
        return pair_95e3::__Cr_new_T_T_155_a811d(__first, i);
    }
    pair_95e3::__Cr_new_T_T_155_a811d(__first, __first)
}

#[inline]
pub unsafe fn __unique_fec4(
    mut __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    __pred: *mut __equal_to,
) -> pair_1ffb {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_1e5e(__first, __last, *__pred, proj);
    if !__Cr_op_eq_T_T_bc68b::<f32>(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut i);
        while !{
            let p_1 = __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f32>;
            __Cr_op_eq_T_T_bc68b::<f32>(*p_1, __last)
        } {
            if !(*__pred).call_f32_f32(*__first.op_deref(), *i.op_deref()) {
                *(*__wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut __first)).op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<f32>(i);
            }
        }
        __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut __first);
        return pair_1ffb::__Cr_new_T_T_155_a811d(__first, i);
    }
    pair_1ffb::__Cr_new_T_T_155_a811d(__first, __first)
}

#[inline]
pub unsafe fn __unique_cb78(
    mut __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __pred: *mut __equal_to,
) -> pair_90db {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_6d2b(__first, __last, *__pred, proj);
    if !__Cr_op_eq_T_T_bc68b::<i32>(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter::<*mut i32>::__Cr_op_inc_0be8d(&raw mut i);
        while !{
            let p_1 = __wrap_iter::<*mut i32>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut i32>;
            __Cr_op_eq_T_T_bc68b::<i32>(*p_1, __last)
        } {
            if !(*__pred).call_i32_i32(*__first.op_deref(), *i.op_deref()) {
                *(*__wrap_iter::<*mut i32>::__Cr_op_inc_0be8d(&raw mut __first)).op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<i32>(i);
            }
        }
        __wrap_iter::<*mut i32>::__Cr_op_inc_0be8d(&raw mut __first);
        return pair_90db::__Cr_new_T_T_155_a811d(__first, i);
    }
    pair_90db::__Cr_new_T_T_155_a811d(__first, __first)
}

#[inline]
pub unsafe fn __unique_7eba(
    mut __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __pred: *mut __equal_to,
) -> pair_f3c4 {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_f7c0(__first, __last, *__pred, proj);
    if !__Cr_op_eq_T_T_bc68b::<u32>(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut i);
        while !{
            let p_1 = __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut u32>;
            __Cr_op_eq_T_T_bc68b::<u32>(*p_1, __last)
        } {
            if !(*__pred).call_u32_u32(*__first.op_deref(), *i.op_deref()) {
                *(*__wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first)).op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<u32>(i);
            }
        }
        __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut __first);
        return pair_f3c4::__Cr_new_T_T_155_a811d(__first, i);
    }
    pair_f3c4::__Cr_new_T_T_155_a811d(__first, __first)
}

#[inline]
pub unsafe fn __unique_2993(
    mut __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __pred: *mut __equal_to,
) -> pair_5d0b {
    let proj = rt::room!(__identity);
    __first = __adjacent_find_b1ab(__first, __last, *__pred, proj);
    if !__Cr_op_eq_T_T_bc68b::<usize>(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut i);
        while !{
            let p_1 = __wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut usize>;
            __Cr_op_eq_T_T_bc68b::<usize>(*p_1, __last)
        } {
            if !(*__pred).call_usize_usize(*__first.op_deref(), *i.op_deref()) {
                *(*__wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut __first)).op_deref() =
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<usize>(i);
            }
        }
        __wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut __first);
        return pair_5d0b::__Cr_new_T_T_155_a811d(__first, i);
    }
    pair_5d0b::__Cr_new_T_T_155_a811d(__first, __first)
}

#[inline]
pub unsafe fn __unique_8242(
    mut __first: *mut u32,
    __last: *mut u32,
    __pred: *mut __equal_to,
) -> pair<*mut u32, *mut u32> {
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
                } = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<u32>(i);
            }
        }
        __first = __first.add(1);
        return pair::<*mut u32, *mut u32>::__Cr_new_T_T_155_a811d(__first, i);
    }
    pair::<*mut u32, *mut u32>::__Cr_new_T_T_155_a811d(__first, __first)
}

#[inline]
pub unsafe fn __unique_142d(
    mut __first: *mut usize,
    __last: *mut usize,
    __pred: *mut __equal_to,
) -> pair<*mut usize, *mut usize> {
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
                } = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<usize>(i);
            }
        }
        __first = __first.add(1);
        return pair::<*mut usize, *mut usize>::__Cr_new_T_T_155_a811d(__first, i);
    }
    pair::<*mut usize, *mut usize>::__Cr_new_T_T_155_a811d(__first, __first)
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
    __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    mut __pred: __equal_to,
) -> __wrap_iter<*mut f64> {
    __unique_299e(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique___wrap_iter_f32_ptr___equal_to(
    __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    mut __pred: __equal_to,
) -> __wrap_iter<*mut f32> {
    __unique_fec4(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique___wrap_iter_i32_ptr___equal_to(
    __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    mut __pred: __equal_to,
) -> __wrap_iter<*mut i32> {
    __unique_cb78(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique___wrap_iter_u32_ptr___equal_to(
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    mut __pred: __equal_to,
) -> __wrap_iter<*mut u32> {
    __unique_7eba(__first, __last, &raw mut __pred).first
}

#[inline]
pub unsafe fn unique___wrap_iter_usize_ptr___equal_to(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    mut __pred: __equal_to,
) -> __wrap_iter<*mut usize> {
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
    __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
) -> __wrap_iter<*mut f64> {
    unique___wrap_iter_f64_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique___wrap_iter_f32_ptr(
    __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
) -> __wrap_iter<*mut f32> {
    unique___wrap_iter_f32_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique___wrap_iter_i32_ptr(
    __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
) -> __wrap_iter<*mut i32> {
    unique___wrap_iter_i32_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique___wrap_iter_u32_ptr(
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
) -> __wrap_iter<*mut u32> {
    unique___wrap_iter_u32_ptr___equal_to(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn unique___wrap_iter_usize_ptr(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
) -> __wrap_iter<*mut usize> {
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
