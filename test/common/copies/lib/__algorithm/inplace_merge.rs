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
use crate::lib::__functional::identity::__identity;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::test_::common::copies::lib::__algorithm::lower_bound::lower_bound_d360;
use crate::test_::common::copies::lib::__algorithm::move_::{__move_671b, __move_e322};
use crate::test_::common::copies::lib::__algorithm::rotate::__rotate_0aad;
use crate::test_::common::copies::lib::__algorithm::upper_bound::__upper_bound_1c33;
use crate::test_::common::copies::lib::__iterator::reverse_iterator::{
    op_eq_f2a0, op_ne_TestInfo_ptr_ptr_cd0f, reverse_iterator_TestInfo_ptr_ptr,
    reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_TestInfo_ptr_ptr, op_eq___wrap_iter_TestInfo_ptr_ptr_ref,
};
use crate::test_::common::copies::lib::__memory::construct_at::__construct_at_TestInfo_ptr_9eda;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_TestInfo_ptr___destruct_n_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::src::gtest::TestSuite_Run_Lambda;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invert_Lambda_ref {
    pub __p_: *mut TestSuite_Run_Lambda,
}

impl __invert_Lambda_ref {
    #[inline]
    pub unsafe fn new(__p: *mut TestSuite_Run_Lambda) -> Self { Self { __p_: __p } }

    #[inline]
    pub unsafe fn call_TestInfo_ptr_TestInfo_ptr(this: *mut Self, __x: *mut TestInfo, __y: *mut TestInfo) -> bool {
        TestSuite_Run_Lambda::call((*this).__p_, __y, __x)
    }
}

pub unsafe fn __half_inplace_merge_6b47(
    mut __first1: *mut *mut TestInfo,
    __last1: *mut *mut TestInfo,
    mut __first2: __wrap_iter_TestInfo_ptr_ptr,
    __last2: __wrap_iter_TestInfo_ptr_ptr,
    mut __result: __wrap_iter_TestInfo_ptr_ptr,
    __comp: *mut TestSuite_Run_Lambda,
) {
    while __first1 != __last1 {
        if op_eq___wrap_iter_TestInfo_ptr_ptr_ref(__first2, __last2) {
            __move_671b(__first1, __last1, __result);
            return;
        }
        if TestSuite_Run_Lambda::call(__comp, *__first2.op_deref(), *__first1) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_08fc(__first2);
            __wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_TestInfo_ptr_ptr_ref_0(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __half_inplace_merge_9602(
    mut __first1: reverse_iterator_TestInfo_ptr_ptr,
    __last1: reverse_iterator_TestInfo_ptr_ptr,
    mut __first2: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
    __last2: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
    mut __result: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
    __comp: *mut __invert_Lambda_ref,
) {
    while op_ne_TestInfo_ptr_ptr_cd0f(__first1, __last1) {
        if op_eq_f2a0(__first2, __last2) {
            __move_e322(__first1, __last1, __result);
            return;
        }
        if __invert_Lambda_ref::call_TestInfo_ptr_TestInfo_ptr(__comp, *__first2.op_deref(), *__first1.op_deref()) {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_84d8(__first2);
            reverse_iterator___wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut __first2);
        } else {
            *__result.op_deref() = *_IterOps__ClassicAlgPolicy::__iter_move_4484(__first1);
            reverse_iterator_TestInfo_ptr_ptr::op_inc(&raw mut __first1);
        }
        reverse_iterator___wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut __result);
    }
}

pub unsafe fn __buffered_inplace_merge_ede2(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __middle: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
    __comp: *mut TestSuite_Run_Lambda,
    __len1: isize,
    __len2: isize,
    __buff: *mut *mut TestInfo,
) {
    let mut d = __destruct_n::__Cr_new_usize_e0045(0);
    let _h2 = rt::scoped(unique_ptr_TestInfo_ptr___destruct_n_ref::new___destruct_n_ref_0(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !op_eq___wrap_iter_TestInfo_ptr_ptr_ref(i, __middle) {
            __construct_at_TestInfo_ptr_9eda(p, *_IterOps__ClassicAlgPolicy::__iter_move_08fc(i));
            __wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_6b47(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p_2 = __buff;
        let mut i_2 = __middle;
        while !op_eq___wrap_iter_TestInfo_ptr_ptr_ref(i_2, __last) {
            __construct_at_TestInfo_ptr_9eda(p_2, *_IterOps__ClassicAlgPolicy::__iter_move_08fc(i_2));
            __wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut i_2);
            p_2 = p_2.add(1);
        }
        __half_inplace_merge_9602(
            reverse_iterator_TestInfo_ptr_ptr::new(p_2),
            reverse_iterator_TestInfo_ptr_ptr::new(__buff),
            reverse_iterator___wrap_iter_TestInfo_ptr_ptr::new(__middle),
            reverse_iterator___wrap_iter_TestInfo_ptr_ptr::new(__first),
            reverse_iterator___wrap_iter_TestInfo_ptr_ptr::new(__last),
            &mut __invert_Lambda_ref::new(__comp),
        );
    }
}

pub unsafe fn __inplace_merge_5ffd(
    mut __first: __wrap_iter_TestInfo_ptr_ptr,
    mut __middle: __wrap_iter_TestInfo_ptr_ptr,
    mut __last: __wrap_iter_TestInfo_ptr_ptr,
    __comp: *mut TestSuite_Run_Lambda,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut *mut TestInfo,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge_ede2(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if TestSuite_Run_Lambda::call(__comp, *__middle.op_deref(), *__first.op_deref()) {
                break;
            }
            __wrap_iter_TestInfo_ptr_ptr::op_inc(&raw mut __first);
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
        let mut m1 = __wrap_iter_TestInfo_ptr_ptr::new();
        let mut m2 = __wrap_iter_TestInfo_ptr_ptr::new();
        let mut len11: isize = 0;
        let mut len21: isize = 0;
        // binary search smaller range
        if __len1 < __len2 {
            len21 = __len2 / 2;
            m2 = __middle;
            _IterOps__ClassicAlgPolicy::advance_b697(&raw mut m2, len21);
            m1 = __upper_bound_1c33(__first, __middle, m2.op_deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = _IterOps__ClassicAlgPolicy::distance___wrap_iter_TestInfo_ptr_ptr(__first, m1);
        } else {
            if __len1 == 1 {
                // It is known *__first > *__middle
                _IterOps__ClassicAlgPolicy::iter_swap_548e(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            _IterOps__ClassicAlgPolicy::advance_b697(&raw mut m1, len11);
            m2 = lower_bound_d360(__middle, __last, m1.op_deref(), *__comp);
            len21 = _IterOps__ClassicAlgPolicy::distance___wrap_iter_TestInfo_ptr_ptr(__middle, m2);
        }
        let len12: isize = __len1.wrapping_sub(len11);
        let len22: isize = __len2.wrapping_sub(len21);
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate_0aad(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge_5ffd(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge_5ffd(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}
