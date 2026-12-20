//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/stable_sort.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_cf9af, __wrap_iter_pair_usize_i32_ptr};
use crate::lib::__memory::construct_at::__Cr___construct_at_T_T_43_58845;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::{unique_ptr_pair_usize_i32_8c0d, unique_ptr_pair_usize_i32___destruct_n_ref};
use crate::lib::__memory::unique_temporary_buffer::__allocate_unique_temporary_buffer;
use crate::lib::__utility::pair::{pair, pair_pair_usize_i32_ptr_isize};
use crate::test_::unittests::copies::lib::__algorithm::inplace_merge::__inplace_merge_467a;
use crate::test_::unittests::copies::lib::__algorithm::sort::__insertion_sort_5d14;

pub unsafe fn __insertion_sort_move_fa6a(
    mut __first1: __wrap_iter_pair_usize_i32_ptr,
    __last1: __wrap_iter_pair_usize_i32_ptr,
    __first2: *mut pair<usize, i32>,
    __comp: *mut __Cr___less_9257e,
) {
    if !__Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(__first1, __last1) {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let mut h = unique_ptr_pair_usize_i32___destruct_n_ref::new_T___destruct_n_ref_170(__first2, &raw mut d);
        let ___h = rt::guard(&raw mut h);
        let mut last2 = __first2;
        __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
            last2,
            *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__first1),
        );
        last2 = last2.add(1);
        while !{
            let p_1 = __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut __first1)
                as *const __wrap_iter_pair_usize_i32_ptr;
            __Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(*p_1, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if (*__comp).call_pair_usize_i32_pair_usize_i32(*__first1.op_deref(), *i2) {
                __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && (*__comp).call_pair_usize_i32_pair_usize_i32(*__first1.op_deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair::<usize, i32>::__Cr_op_assign_T_a1b69(j2, i2);
                    j2 = j2.sub(1);
                }
                pair::<usize, i32>::__Cr_op_assign_T_a1b69(
                    j2,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__first1),
                );
            } else {
                __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                    j2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        unique_ptr_pair_usize_i32___destruct_n_ref::release(&raw mut h);
    }
}

pub unsafe fn __merge_move_construct_19d5(
    mut __first1: __wrap_iter_pair_usize_i32_ptr,
    __last1: __wrap_iter_pair_usize_i32_ptr,
    mut __first2: __wrap_iter_pair_usize_i32_ptr,
    __last2: __wrap_iter_pair_usize_i32_ptr,
    mut __result: *mut pair<usize, i32>,
    __comp: *mut __Cr___less_9257e,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let mut h = unique_ptr_pair_usize_i32___destruct_n_ref::new_T___destruct_n_ref_170(__result, &raw mut d);
    let ___h = rt::guard(&raw mut h);
    loop {
        if __Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(__first1, __last1) {
            while !__Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(__first2, __last2) {
                __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__first2),
                );
                __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut __first2);
                __result = __result.add(1);
            }
            unique_ptr_pair_usize_i32___destruct_n_ref::release(&raw mut h);
            return;
        }
        if __Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(__first2, __last2) {
            while !__Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(__first1, __last1) {
                __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                    __result,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__first1),
                );
                __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut __first1);
                __result = __result.add(1);
            }
            unique_ptr_pair_usize_i32___destruct_n_ref::release(&raw mut h);
            return;
        }
        if (*__comp).call_pair_usize_i32_pair_usize_i32(*__first2.op_deref(), *__first1.op_deref()) {
            __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__first2),
            );
            __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                __result,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__first1),
            );
            __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign_72d1(
    mut __first1: *mut pair<usize, i32>,
    __last1: *mut pair<usize, i32>,
    mut __first2: *mut pair<usize, i32>,
    __last2: *mut pair<usize, i32>,
    mut __result: __wrap_iter_pair_usize_i32_ptr,
    __comp: *mut __Cr___less_9257e,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair::<usize, i32>::__Cr_op_assign_T_a1b69(
                    __result.op_deref(),
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, i32>>(__first1),
                );
                __first1 = __first1.add(1);
                __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut __result);
            }
            return;
        }
        if (*__comp).call_pair_usize_i32_pair_usize_i32(*__first2, *__first1) {
            pair::<usize, i32>::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, i32>>(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair::<usize, i32>::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, i32>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut __result);
    }
    while __first2 != __last2 {
        pair::<usize, i32>::__Cr_op_assign_T_a1b69(
            __result.op_deref(),
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, i32>>(__first2),
        );
        __first2 = __first2.add(1);
        __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut __result);
    }
}

pub unsafe fn __stable_sort_move_37cd(
    __first1: __wrap_iter_pair_usize_i32_ptr,
    mut __last1: __wrap_iter_pair_usize_i32_ptr,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
    mut __first2: *mut pair<usize, i32>,
) {
    match __len {
        0 => return,
        1 => {
            __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                __first2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::__Cr_new_usize_e0045(0);
            let mut h2 = unique_ptr_pair_usize_i32___destruct_n_ref::new_T___destruct_n_ref_170(__first2, &raw mut d);
            let ___h2 = rt::guard(&raw mut h2);
            let p_1 = (*__wrap_iter_pair_usize_i32_ptr::__Cr_op_dec_62b7f(&raw mut __last1)).op_deref()
                as *const pair<usize, i32>;
            let p_2 = __first1.op_deref() as *const pair<usize, i32>;
            if (*__comp).call_pair_usize_i32_pair_usize_i32(*p_1, *p_2) {
                __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__last1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__first1),
                );
            } else {
                __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__first1),
                );
                __first2 = __first2.add(1);
                __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                    __first2,
                    *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__last1),
                );
            }
            unique_ptr_pair_usize_i32___destruct_n_ref::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move_fa6a(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.__Cr_op_add_isize_const_972f5(l2);
    __stable_sort_2e85(__first1, m, __comp, l2, __first2, l2);
    __stable_sort_2e85(m, __last1, __comp, __len.wrapping_sub(l2), __first2.offset(l2), __len.wrapping_sub(l2));
    __merge_move_construct_19d5(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort_2e85(
    __first: __wrap_iter_pair_usize_i32_ptr,
    mut __last: __wrap_iter_pair_usize_i32_ptr,
    __comp: *mut __Cr___less_9257e,
    __len: isize,
    __buff: *mut pair<usize, i32>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            let p_1 = (*__wrap_iter_pair_usize_i32_ptr::__Cr_op_dec_62b7f(&raw mut __last)).op_deref()
                as *const pair<usize, i32>;
            let p_2 = __first.op_deref() as *const pair<usize, i32>;
            if (*__comp).call_pair_usize_i32_pair_usize_i32(*p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_6094b::<usize, i32>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_5d14(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.__Cr_op_add_isize_const_972f5(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::__Cr_new_usize_e0045(0);
        let _h2 =
            rt::scoped(unique_ptr_pair_usize_i32___destruct_n_ref::new_T___destruct_n_ref_170(__buff, &raw mut d));
        __stable_sort_move_37cd(__first, m, __comp, l2, __buff);
        __stable_sort_move_37cd(m, __last, __comp, __len.wrapping_sub(l2), __buff.offset(l2));
        __merge_move_assign_72d1(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort_2e85(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort_2e85(m, __last, __comp, __len.wrapping_sub(l2), __buff, __buff_size);
    __inplace_merge_467a(__first, m, __last, __comp, l2, __len.wrapping_sub(l2), __buff, __buff_size);
}

pub unsafe fn __stable_sort_impl_5acb(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
    __comp: *mut __Cr___less_9257e,
) {
    let len = __Cr_op_sub_T_T_218_cf9af::<pair<usize, i32>>(__last, __first);
    let mut unique_buf = unique_ptr_pair_usize_i32_8c0d::new();
    let ___unique_buf = rt::guard(&raw mut unique_buf);
    let mut buf = pair_pair_usize_i32_ptr_isize::__Cr_new_T_T_141_d5787(std::ptr::null_mut::<pair<usize, i32>>(), 0);
    if len > 0 {
        unique_ptr_pair_usize_i32_8c0d::op_assign(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer::<pair<usize, i32>>(len)).0,
        );
        buf.first = unique_buf.__Cr_get_const_f88af();
        buf.second = (*unique_ptr_pair_usize_i32_8c0d::get_deleter(&raw mut unique_buf)).__count_;
    }
    __stable_sort_2e85(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn stable_sort_0124(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
    mut __comp: __Cr___less_9257e,
) {
    __stable_sort_impl_5acb(__first, __last, &raw mut __comp);
}

pub unsafe fn stable_sort___wrap_iter_pair_usize_i32_ptr(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
) {
    stable_sort_0124(__first, __last, rt::zeroed!(__Cr___less_9257e));
}
