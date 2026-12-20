//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::experimental::redline::copies::lib::__algorithm::iter_swap::{
    iter_swap_3127, iter_swap_8699, iter_swap_Tunable_ptr_ptr_Tunable_ptr_ptr, iter_swap_vector_usize_ptr_b06f,
};
use crate::experimental::redline::copies::lib::__iterator::advance::{advance_9690, advance_b27a};
use crate::experimental::redline::copies::lib::__iterator::distance::{distance_2eb0, distance___wrap_iter_u32_ptr};
use crate::experimental::redline::copies::lib::__iterator::next::{next_26a2, next___wrap_iter_u32_ptr_0};
use crate::experimental::redline::copies::lib::__iterator::prev::prev___wrap_iter_u32_ptr_0;
use crate::experimental::redline::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_5dc6, reverse_iterator___wrap_iter_u32_ptr, reverse_iterator_pair_Slot_Statement_ptr_ptr,
    reverse_iterator_u32_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Entry_ptr, __wrap_iter_Variable_ptr, __wrap_iter_pair_Slot_Statement_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__utility::pair::pair_Slot_Statement_ptr;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::corpus::corpus::RarityState_Entry;
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__vector::vector::vector_usize;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_u32_ptr;

impl _IterOps__ClassicAlgPolicy {
    // advance
    #[inline]
    pub unsafe fn advance_5940(__iter: *mut __wrap_iter_pair_Slot_Statement_ptr_ptr, __count: isize) {
        advance_b27a(__iter, __count);
    }

    #[inline]
    pub unsafe fn advance___wrap_iter_u32_ptr_isize(__iter: *mut __wrap_iter_u32_ptr, __count: isize) {
        advance_9690(__iter, __count);
    }

    // distance
    #[inline]
    pub unsafe fn distance_fc73(
        __first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
        __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    ) -> isize {
        distance_2eb0(__first, __last)
    }

    #[inline]
    pub unsafe fn distance___wrap_iter_u32_ptr(__first: __wrap_iter_u32_ptr, __last: __wrap_iter_u32_ptr) -> isize {
        distance___wrap_iter_u32_ptr(__first, __last)
    }

    // iter_move
    #[inline]
    pub unsafe fn __iter_move_Tunable_ptr_ptr_ref_0(__i: *mut *const Tunable) -> *mut *const Tunable { __i }

    #[inline]
    pub unsafe fn __iter_move_Tunable_ptr_ptr_0(__i: *mut *const Tunable) -> *mut *const Tunable { __i }

    #[inline]
    pub unsafe fn __iter_move___wrap_iter_Entry_ptr_ref_0(__i: __wrap_iter_Entry_ptr) -> *mut RarityState_Entry {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_d072(__i: __wrap_iter_pair_Slot_Statement_ptr_ptr) -> *mut pair_Slot_Statement_ptr {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_29b2(__i: *mut pair_Slot_Statement_ptr) -> *mut pair_Slot_Statement_ptr { __i }

    #[inline]
    pub unsafe fn __iter_move_b55d(__i: reverse_iterator_5dc6) -> *mut pair_Slot_Statement_ptr { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_9aba(__i: reverse_iterator___wrap_iter_u32_ptr) -> *mut u32 { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_4bcf(__i: reverse_iterator_pair_Slot_Statement_ptr_ptr) -> *mut pair_Slot_Statement_ptr {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_reverse_iterator_u32_ptr_ref_0(__i: reverse_iterator_u32_ptr) -> *mut u32 {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_vector_usize_ptr_ref_0(__i: *mut vector_usize) -> *mut vector_usize { __i }

    #[inline]
    pub unsafe fn __iter_move_vector_usize_ptr_0(__i: *mut vector_usize) -> *mut vector_usize { __i }

    // iter_swap
    #[inline]
    pub unsafe fn iter_swap_a476(__a: *mut *const Tunable, __b: *mut *const Tunable) {
        iter_swap_Tunable_ptr_ptr_Tunable_ptr_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_3caa(__a: *mut *const Tunable, __b: *mut *const Tunable) {
        iter_swap_Tunable_ptr_ptr_Tunable_ptr_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_290b(__a: __wrap_iter_Variable_ptr, __b: __wrap_iter_Variable_ptr) {
        iter_swap_8699(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_95e2(
        __a: __wrap_iter_pair_Slot_Statement_ptr_ptr,
        __b: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    ) {
        iter_swap_3127(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_8f05(__a: *mut vector_usize, __b: *mut vector_usize) {
        iter_swap_vector_usize_ptr_b06f(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_2a31(__a: *mut vector_usize, __b: *mut vector_usize) {
        iter_swap_vector_usize_ptr_b06f(__a, __b);
    }

    // next
    #[inline]
    pub unsafe fn next_Tunable_ptr_ptr(p1: *mut *const Tunable, __last: *mut *const Tunable) -> *mut *const Tunable {
        __last
    }

    #[inline]
    pub unsafe fn next_08c4(
        p1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
        __last: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    ) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next_vector_usize_ptr(p1: *mut vector_usize, __last: *mut vector_usize) -> *mut vector_usize {
        __last
    }

    #[inline]
    pub unsafe fn next_46d5(
        __it: __wrap_iter_pair_Slot_Statement_ptr_ptr,
        __n: isize,
    ) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
        next_26a2(__it, __n)
    }

    #[inline]
    pub unsafe fn next___wrap_iter_u32_ptr_ref(__it: __wrap_iter_u32_ptr, __n: isize) -> __wrap_iter_u32_ptr {
        next___wrap_iter_u32_ptr_0(__it, __n)
    }

    // prev
    #[inline]
    pub unsafe fn prev___wrap_iter_u32_ptr_ref(__iter: __wrap_iter_u32_ptr, __n: isize) -> __wrap_iter_u32_ptr {
        prev___wrap_iter_u32_ptr_0(__iter, __n)
    }

    // advance with sentinel, a la std::ranges::advance
    #[inline]
    pub unsafe fn __advance_to___wrap_iter_u32_ptr(
        __iter: *mut __wrap_iter_u32_ptr,
        __count: isize,
        __sentinel: __wrap_iter_u32_ptr,
    ) -> isize {
        Self::__advance_to___wrap_iter_u32_ptr_random_access_iterator_tag(
            __iter,
            __count,
            __sentinel,
            rt::zeroed!(random_access_iterator_tag),
        )
    }

    // advance with sentinel, a la std::ranges::advance -- RandomIterator specialization
    #[inline]
    pub unsafe fn __advance_to___wrap_iter_u32_ptr_random_access_iterator_tag(
        __iter: *mut __wrap_iter_u32_ptr,
        __count: isize,
        __sentinel: __wrap_iter_u32_ptr,
        p4: random_access_iterator_tag,
    ) -> isize {
        let mut dist = Self::distance___wrap_iter_u32_ptr(*__iter, __sentinel);
        rt::check!(__count == 0 || (dist < 0) == (__count < 0), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"iterator_operations.h:209: libc++ Hardening assertion __count == 0 || (__dist < 0) == (__count < 0) failed: __sentinel must precede __iter when __count < 0\n".as_ptr()));
        if __count < 0 {
            dist = if dist > __count { dist } else { __count };
        } else {
            dist = if dist < __count { dist } else { __count };
        }
        __wrap_iter_u32_ptr::op_add_assign(__iter, dist);
        __count.wrapping_sub(dist)
    }
}
