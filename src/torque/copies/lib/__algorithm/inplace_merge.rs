//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/inplace_merge.h

use crate::lib::__algorithm::inplace_merge::__invert;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_eq_T_T_198_c4199, __Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::construct_at::__Cr___construct_at_T_T_43_39fcf;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_b539b;
use crate::src::torque::copies::lib::__algorithm::lower_bound::lower_bound_e4fb;
use crate::src::torque::copies::lib::__algorithm::move_::{__move_3c3c, __move_7c98};
use crate::src::torque::copies::lib::__algorithm::rotate::__rotate_315f;
use crate::src::torque::copies::lib::__algorithm::upper_bound::__upper_bound_5a51;
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::rust_generator::NameOverloads_Lambda_1474;

impl __invert<*mut NameOverloads_Lambda_1474> {
    #[inline]
    pub unsafe fn call_29e0(this: *mut Self, __x: *const ExternMacro, __y: *const ExternMacro) -> bool {
        NameOverloads_Lambda_1474::call((*this).__p_, __y, __x)
    }
}

pub unsafe fn __half_inplace_merge_b54f(
    mut __first1: *mut *const ExternMacro,
    __last1: *mut *const ExternMacro,
    mut __first2: __wrap_iter<*mut *const ExternMacro>,
    __last2: __wrap_iter<*mut *const ExternMacro>,
    mut __result: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloads_Lambda_1474,
) {
    while __first1 != __last1 {
        if __Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__first2, __last2) {
            __move_3c3c(__first1, __last1, __result);
            return;
        }
        if NameOverloads_Lambda_1474::call(__comp, *__first2.op_deref(), *__first1) {
            *__result.op_deref() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(__first2);
            __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __first2);
        } else {
            *__result.op_deref() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<*const ExternMacro>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_7157(
    mut __first1: reverse_iterator<*mut *const ExternMacro>,
    __last1: reverse_iterator<*mut *const ExternMacro>,
    mut __first2: reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
    __last2: reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
    mut __result: reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
    __comp: *mut __invert<*mut NameOverloads_Lambda_1474>,
) {
    while __Cr_op_ne_T_T_222_178e3::<*const ExternMacro>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_c4199::<*const ExternMacro>(__first2, __last2) {
            __move_7c98(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut NameOverloads_Lambda_1474>::call_29e0(
            __comp,
            *__first2.__Cr_op_deref_const_390b9(),
            *__first1.__Cr_op_deref_const_71233(),
        ) {
            *__result.__Cr_op_deref_const_390b9() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_3dc09::<*const ExternMacro>(__first2);
            reverse_iterator::<__wrap_iter<*mut *const ExternMacro>>::__Cr_op_inc_993af(&raw mut __first2);
        } else {
            *__result.__Cr_op_deref_const_390b9() =
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<*const ExternMacro>(__first1);
            reverse_iterator::<*mut *const ExternMacro>::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter<*mut *const ExternMacro>>::__Cr_op_inc_993af(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __buffered_inplace_merge_3ce6(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __middle: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloads_Lambda_1474,
    __len1: isize,
    __len2: isize,
    __buff: *mut *const ExternMacro,
) {
    let mut d: __destruct_n = __destruct_n::__Cr_new_usize_2d51b(0);
    let _h2 = rt::scoped(<__Cr_unique_ptr_b539b<*const ExternMacro, *mut __destruct_n>>::new_T___destruct_n_ref_170(
        __buff, &raw mut d,
    ));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !__Cr_op_eq_T_T_bc68b::<*const ExternMacro>(i, __middle) {
            __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                p,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(i),
            );
            __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_b54f(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !__Cr_op_eq_T_T_bc68b::<*const ExternMacro>(i_2, __last) {
            __Cr___construct_at_T_T_43_39fcf::<*const ExternMacro>(
                p_2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<*const ExternMacro>(i_2),
            );
            __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_7157(
            reverse_iterator::<*mut *const ExternMacro>::new(p_2),
            reverse_iterator::<*mut *const ExternMacro>::new(__buff),
            reverse_iterator::<__wrap_iter<*mut *const ExternMacro>>::new(__middle),
            reverse_iterator::<__wrap_iter<*mut *const ExternMacro>>::new(__first),
            reverse_iterator::<__wrap_iter<*mut *const ExternMacro>>::new(__last),
            &mut __invert::<*mut NameOverloads_Lambda_1474>::new(__comp),
        );
    }
}

pub unsafe fn __inplace_merge_ff36(
    mut __first: __wrap_iter<*mut *const ExternMacro>,
    mut __middle: __wrap_iter<*mut *const ExternMacro>,
    mut __last: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloads_Lambda_1474,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut *const ExternMacro,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_3ce6(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if NameOverloads_Lambda_1474::call(__comp, *__middle.op_deref(), *__first.op_deref()) {
                break;
            }
            __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __first);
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
        let mut m1: __wrap_iter<*mut *const ExternMacro>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<*mut *const ExternMacro>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<*const ExternMacro>(&raw mut m2, len21);
            m1 = __upper_bound_5a51(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<*const ExternMacro>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_0f5dd::<*const ExternMacro>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_0a279::<*const ExternMacro>(&raw mut m1, len11);
            m2 = lower_bound_e4fb(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_d3af5::<*const ExternMacro>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_315f(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_ff36(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_ff36(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}
