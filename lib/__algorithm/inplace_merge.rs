//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/inplace_merge.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::__Cr___move_T_T_T_111_8070b;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_eq_T_T_198_12cd5, __Cr_op_ne_T_T_222_178e3};
use crate::lib::__memory::construct_at::__Cr___construct_at_T_T_43_58845;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__utility::pair::pair;
use crate::lib::span::__Cr_span_af3c9;
#[cfg(feature = "v8")]
use crate::lib::__algorithm::lower_bound::lower_bound_pair_i32_Node_ptr_ptr;
#[cfg(feature = "v8")]
use crate::lib::__algorithm::rotate::__rotate_441d;
#[cfg(feature = "v8")]
use crate::lib::__algorithm::upper_bound::__upper_bound_pair_i32_Node_ptr_ptr;
#[cfg(feature = "v8")]
use crate::lib::__iterator::reverse_iterator::reverse_iterator_pair_i32_Node_ptr_ptr;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_cee4;
#[cfg(feature = "v8")]
use crate::src::copies::lib::__algorithm::move_::__move_2b92;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::Node;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::MaglevReducer_FlushNodesToBlock_Lambda;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::FirstLessThan;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invert<_Predicate> {
    pub __p_: _Predicate,
}

#[cfg(feature = "v8")]
pub type __invert_FirstLessThan_span_const_u8_ref = __invert<*mut FirstLessThan<__Cr_span_af3c9<u8, *const u8>>>;

impl<T: Copy> __invert<*mut T> {
    #[inline]
    pub unsafe fn new(__p: *mut T) -> Self { Self { __p_: __p } }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invert<*mut MaglevReducer_FlushNodesToBlock_Lambda<T>> {
    #[inline]
    pub unsafe fn call_pair_i32_Node_ptr_ref(
        this: *mut Self,
        __x: pair<i32, *mut Node>,
        __y: pair<i32, *mut Node>,
    ) -> bool {
        MaglevReducer_FlushNodesToBlock_Lambda::<T>::call((*this).__p_, __y, __x)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invert<*mut FirstLessThan<T>> {
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        __x: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
        __y: *const pair<__Cr_span_af3c9<u8, *const u8>, T>,
    ) -> bool {
        FirstLessThan::<T>::call((*this).__p_, __y, __x)
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __half_inplace_merge<T: Copy>(
    mut __first1: *mut pair<i32, *mut Node>,
    __last1: *mut pair<i32, *mut Node>,
    mut __first2: *mut pair<i32, *mut Node>,
    __last2: *mut pair<i32, *mut Node>,
    mut __result: *mut pair<i32, *mut Node>,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            __Cr___move_T_T_T_111_8070b::<i32, *mut Node>(__first1, __last1, __result);
            return;
        }
        if MaglevReducer_FlushNodesToBlock_Lambda::<T>::call(__comp, *__first2, *__first1) {
            pair::<i32, *mut Node>::__Cr_op_assign_T_a1b69(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair::<i32, *mut Node>::__Cr_op_assign_T_a1b69(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __result = __result.add(1);
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "v8")]
pub unsafe fn __half_inplace_merge_reverse_iterator_pair_i32_Node_ptr_ptr<T: Copy>(
    mut __first1: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last1: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __first2: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last2: reverse_iterator_pair_i32_Node_ptr_ptr,
    mut __result: reverse_iterator_pair_i32_Node_ptr_ptr,
    __comp: *mut __invert<*mut MaglevReducer_FlushNodesToBlock_Lambda<T>>,
) {
    while __Cr_op_ne_T_T_222_178e3::<pair<i32, *mut Node>>(__first1, __last1) {
        if __Cr_op_eq_T_T_198_12cd5::<pair<i32, *mut Node>>(__first2, __last2) {
            __move_2b92(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut MaglevReducer_FlushNodesToBlock_Lambda<T>>::call_pair_i32_Node_ptr_ref(
            __comp,
            *__first2.__Cr_op_deref_const_71233(),
            *__first1.__Cr_op_deref_const_71233(),
        ) {
            pair::<i32, *mut Node>::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_71233(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<pair<i32, *mut Node>>(__first2),
            );
            reverse_iterator_pair_i32_Node_ptr_ptr::__Cr_op_inc_a5871(&raw mut __first2);
        } else {
            pair::<i32, *mut Node>::__Cr_op_assign_T_a1b69(
                __result.__Cr_op_deref_const_71233(),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_fc217::<pair<i32, *mut Node>>(__first1),
            );
            reverse_iterator_pair_i32_Node_ptr_ptr::__Cr_op_inc_a5871(&raw mut __first1);
        }
        reverse_iterator_pair_i32_Node_ptr_ptr::__Cr_op_inc_a5871(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

#[cfg(feature = "v8")]
pub unsafe fn __buffered_inplace_merge<T: Copy>(
    __first: *mut pair<i32, *mut Node>,
    __middle: *mut pair<i32, *mut Node>,
    __last: *mut pair<i32, *mut Node>,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
    __len1: isize,
    __len2: isize,
    __buff: *mut pair<i32, *mut Node>,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_cee4::new_T___destruct_n_ref_170(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while i != __middle {
            __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                p,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(i),
            );
            i = i.add(1);
            p = p.add(1);
        }
        __half_inplace_merge::<T>(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while i_2 != __last {
            __Cr___construct_at_T_T_43_58845::<pair<i32, *mut Node>>(
                p_2,
                *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<i32, *mut Node>>(i_2),
            );
            i_2 = i_2.add(1);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_reverse_iterator_pair_i32_Node_ptr_ptr::<T>(
            reverse_iterator_pair_i32_Node_ptr_ptr::new(p_2),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__buff),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__middle),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__first),
            reverse_iterator_pair_i32_Node_ptr_ptr::new(__last),
            &mut __invert::<*mut MaglevReducer_FlushNodesToBlock_Lambda<T>>::new(__comp),
        );
    }
}

#[cfg(feature = "v8")]
pub unsafe fn __inplace_merge<T: Copy>(
    mut __first: *mut pair<i32, *mut Node>,
    mut __middle: *mut pair<i32, *mut Node>,
    mut __last: *mut pair<i32, *mut Node>,
    __comp: *mut MaglevReducer_FlushNodesToBlock_Lambda<T>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair<i32, *mut Node>,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge::<T>(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if MaglevReducer_FlushNodesToBlock_Lambda::<T>::call(__comp, *__middle, *__first) {
                break;
            }
            __first = __first.add(1);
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
        let mut m1: *mut pair<i32, *mut Node>; // "median" of [__first, __middle)
        let mut m2: *mut pair<i32, *mut Node>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<pair<i32, *mut Node>>(&raw mut m2, len21);
            m1 = __upper_bound_pair_i32_Node_ptr_ptr::<T>(__first, __middle, m2, __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<pair<i32, *mut Node>>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_807f5::<i32, *mut Node>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::__Cr_advance_T_isize_85_ed21f::<pair<i32, *mut Node>>(&raw mut m1, len11);
            m2 = lower_bound_pair_i32_Node_ptr_ptr::<T>(__middle, __last, m1, *__comp);
            len21 = _IterOps__ClassicAlgPolicy::__Cr_distance_T_T_92_4106b::<pair<i32, *mut Node>>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_441d(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge::<T>(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge::<T>(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}
