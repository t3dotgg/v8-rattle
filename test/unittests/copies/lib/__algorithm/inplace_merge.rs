//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/inplace_merge.h

use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__algorithm::inplace_merge::__invert;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::{__Cr___move_T_T_T_111_3bad7, __Cr___move_T_T_T_111_576a1};
use crate::lib::__algorithm::rotate::__Cr___rotate_T_T_T_163_aa3f1;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::reverse_iterator::{
    __Cr_op_eq_T_T_198_c4199, __Cr_op_ne_T_T_222_178e3, reverse_iterator, reverse_iterator_pair_usize_i32_ptr,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter_pair_usize_i32_ptr};
use crate::lib::__memory::construct_at::__Cr___construct_at_T_T_43_58845;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::unique_ptr_pair_usize_i32___destruct_n_ref;
use crate::lib::__utility::pair::pair;
use crate::test_::unittests::copies::lib::__algorithm::lower_bound::lower_bound_4f59;
use crate::test_::unittests::copies::lib::__algorithm::upper_bound::__upper_bound_6707;

impl __invert<*mut __Cr___less_9257e> {
    #[inline]
    pub unsafe fn call_pair_usize_i32_pair_usize_i32(
        this: *mut Self,
        __x: pair<usize, i32>,
        __y: pair<usize, i32>,
    ) -> bool {
        (*(*this).__p_).call_pair_usize_i32_pair_usize_i32(__y, __x)
    }
}

pub unsafe fn __half_inplace_merge_3519(
    mut __first1: reverse_iterator_pair_usize_i32_ptr,
    __last1: reverse_iterator_pair_usize_i32_ptr,
    mut __first2: reverse_iterator<__wrap_iter_pair_usize_i32_ptr>,
    __last2: reverse_iterator<__wrap_iter_pair_usize_i32_ptr>,
    mut __result: reverse_iterator<__wrap_iter_pair_usize_i32_ptr>,
    __comp: *mut __invert<*mut __Cr___less_9257e>,
) {
    while __Cr_op_ne_T_T_222_178e3::<pair<usize, i32>>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_c4199::<pair<usize, i32>>(__first2, __last2) {
            __Cr___move_T_T_T_111_3bad7::<usize, i32>(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut __Cr___less_9257e>::call_pair_usize_i32_pair_usize_i32(
            __comp,
            *__first2.__Cr_op_deref_const_390b9(),
            *__first1.__Cr_op_deref_const_71233(),
        ) {
            pair::<usize, i32>::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_3dc09::<pair<usize, i32>>(__first2),
            );
            reverse_iterator::<__wrap_iter_pair_usize_i32_ptr>::__Cr_op_inc_993af(&raw mut __first2);
        } else {
            pair::<usize, i32>::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_390b9(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<pair<usize, i32>>(__first1),
            );
            reverse_iterator_pair_usize_i32_ptr::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter_pair_usize_i32_ptr>::__Cr_op_inc_993af(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_5200(
    mut __first1: *mut pair<usize, i32>,
    __last1: *mut pair<usize, i32>,
    mut __first2: __wrap_iter_pair_usize_i32_ptr,
    __last2: __wrap_iter_pair_usize_i32_ptr,
    mut __result: __wrap_iter_pair_usize_i32_ptr,
    __comp: *mut __Cr___less_9257e,
) {
    while __first1 != __last1 {
        if __Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(__first2, __last2) {
            __Cr___move_T_T_T_111_576a1::<usize, i32>(__first1, __last1, __result);
            return;
        }
        if (*__comp).call_pair_usize_i32_pair_usize_i32(*__first2.op_deref(), *__first1) {
            pair::<usize, i32>::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(__first2),
            );
            __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            pair::<usize, i32>::__Cr_op_assign_T_a1b69(
                __result.op_deref(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<usize, i32>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __buffered_inplace_merge_9192(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __middle: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
    __comp: *mut __Cr___less_9257e,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair<usize, i32>,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_pair_usize_i32___destruct_n_ref::new_T___destruct_n_ref_170(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !__Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(i, __middle) {
            __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                p,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(i),
            );
            __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_5200(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !__Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(i_2, __last) {
            __Cr___construct_at_T_T_43_58845::<pair<usize, i32>>(
                p_2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(i_2),
            );
            __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_3519(
            reverse_iterator_pair_usize_i32_ptr::new(p_2),
            reverse_iterator_pair_usize_i32_ptr::new(__buff),
            reverse_iterator::<__wrap_iter_pair_usize_i32_ptr>::new(__middle),
            reverse_iterator::<__wrap_iter_pair_usize_i32_ptr>::new(__first),
            reverse_iterator::<__wrap_iter_pair_usize_i32_ptr>::new(__last),
            &mut __invert::<*mut __Cr___less_9257e>::new(__comp),
        );
    }
}

pub unsafe fn __inplace_merge_467a(
    mut __first: __wrap_iter_pair_usize_i32_ptr,
    mut __middle: __wrap_iter_pair_usize_i32_ptr,
    mut __last: __wrap_iter_pair_usize_i32_ptr,
    __comp: *mut __Cr___less_9257e,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair<usize, i32>,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_9192(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if (*__comp).call_pair_usize_i32_pair_usize_i32(*__middle.op_deref(), *__first.op_deref()) {
                break;
            }
            __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut __first);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: __wrap_iter_pair_usize_i32_ptr; // "median" of [__first, __middle)
        let mut m2: __wrap_iter_pair_usize_i32_ptr; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair<usize, i32>>(&raw mut m2, len21);
            m1 = __upper_bound_6707(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<usize, i32>>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_6094b::<usize, i32>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<pair<usize, i32>>(&raw mut m1, len11);
            m2 = lower_bound_4f59(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<pair<usize, i32>>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __Cr___rotate_T_T_T_163_aa3f1::<usize, i32>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_467a(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_467a(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}
