//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::lib::__algorithm::iter_swap::{
    __Cr_iter_swap_T_T_23_054df, __Cr_iter_swap_T_T_23_2014f, __Cr_iter_swap_T_T_23_3e1c9, __Cr_iter_swap_T_T_23_5e72f,
    __Cr_iter_swap_T_T_23_bb119, __Cr_iter_swap_T_T_23_d5067, iter_swap___wrap_iter_string_ptr, iter_swap_string_ptr,
};
use crate::lib::__iterator::advance::{
    __Cr_advance_T_isize_65_16805, __Cr_advance_T_isize_65_2bbe3, __Cr_advance_T_isize_65_85423,
    __Cr_advance_T_isize_65_9d151, __cpo_advance, ranges___advance,
};
use crate::lib::__iterator::distance::{
    __Cr_distance_T_T_73_8171f, __Cr_distance_T_T_73_c1179, __Cr_distance_T_T_73_d2a2d, __Cr_distance_T_T_73_f178b,
    __cpo_distance, ranges___distance,
};
use crate::lib::__iterator::iter_move::{__fn, iter_move};
use crate::lib::__iterator::next::{
    __Cr_next_T_isize_28_0b063, __Cr_next_T_isize_28_92ef5, __Cr_next_T_isize_28_989f9, __Cr_next_T_isize_28_ca4eb,
    __cpo_next, __next,
};
use crate::lib::__iterator::prev::{__Cr_prev_T_isize_32_6e16b, __Cr_prev_T_isize_32_fc787};
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::lib::deque::__deque_iterator;
use crate::lib::string::basic_string;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::__algorithm::iter_swap::iter_swap_vector_usize_ptr_b06f;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::__algorithm::iter_swap::iter_swap_4a73;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_State_StateTransition;
#[cfg(feature = "v8")]
use crate::lib::__algorithm::iter_swap::__Cr_iter_swap_T_T_23_e5445;
#[cfg(feature = "v8")]
use crate::lib::__iterator::iter_swap::iter_swap;
#[cfg(feature = "v8")]
use crate::lib::__memory::unique_ptr::unique_ptr_WasmCode;
#[cfg(feature = "v8")]
use crate::src::copies::lib::__algorithm::iter_swap::{
    iter_swap_3e40, iter_swap_43df, iter_swap_AtomicSlot_AtomicSlot, iter_swap_aba3,
};
#[cfg(feature = "v8")]
use crate::src::debug::debug::BreakLocation;
#[cfg(feature = "v8")]
use crate::src::debug::debug_coverage::SharedFunctionInfoAndCount;
#[cfg(feature = "v8")]
use crate::src::objects::slots::{UnalignedSlot, UnalignedSlot_Reference};
#[cfg(feature = "v8")]
use crate::src::objects::slots_atomic::{AtomicSlot, AtomicSlot_Reference};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _IterOps__RangeAlgPolicy {
    pub _empty: u8,
}

impl _IterOps__RangeAlgPolicy {
    pub const advance: ranges___advance = __cpo_advance;

    pub const distance: ranges___distance = __cpo_distance;

    pub const __iter_move: __fn = iter_move;

    #[cfg(feature = "v8")]
    pub const iter_swap: crate::lib::__iterator::iter_swap::__fn = iter_swap;

    pub const next: __next = __cpo_next;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _IterOps__ClassicAlgPolicy {
    pub _empty: u8,
}

impl _IterOps__ClassicAlgPolicy {
    /// advance
    #[inline]
    pub unsafe fn __Cr_advance_T_isize_85_febb1<T: Copy>(__iter: *mut *const T, __count: isize) {
        __Cr_advance_T_isize_65_16805::<T>(__iter, __count);
    }

    #[inline]
    pub unsafe fn __Cr_advance_T_isize_85_ed21f<T: Copy>(__iter: *mut *mut T, __count: isize) {
        __Cr_advance_T_isize_65_2bbe3::<T>(__iter, __count);
    }

    #[inline]
    pub unsafe fn __Cr_advance_T_isize_85_f96ff<T: Copy>(__iter: *mut __wrap_iter<*const T>, __count: isize) {
        __Cr_advance_T_isize_65_9d151::<T>(__iter, __count);
    }

    #[inline]
    pub unsafe fn __Cr_advance_T_isize_85_0a279<T: Copy>(__iter: *mut __wrap_iter<*mut T>, __count: isize) {
        __Cr_advance_T_isize_65_85423::<T>(__iter, __count);
    }

    /// distance
    #[inline]
    pub unsafe fn __Cr_distance_T_T_92_4106b<T: Copy>(__first: *mut T, __last: *mut T) -> isize {
        __Cr_distance_T_T_73_f178b::<T>(__first, __last)
    }

    #[inline]
    pub unsafe fn __Cr_distance_T_T_92_f2e39<T: Copy>(__first: *const T, __last: *const T) -> isize {
        __Cr_distance_T_T_73_8171f::<T>(__first, __last)
    }

    #[inline]
    pub unsafe fn __Cr_distance_T_T_92_2cfd9<T: Copy>(
        __first: __wrap_iter<*const T>,
        __last: __wrap_iter<*const T>,
    ) -> isize {
        __Cr_distance_T_T_73_c1179::<T>(__first, __last)
    }

    #[inline]
    pub unsafe fn __Cr_distance_T_T_92_d3af5<T: Copy>(
        __first: __wrap_iter<*mut T>,
        __last: __wrap_iter<*mut T>,
    ) -> isize {
        __Cr_distance_T_T_73_d2a2d::<T>(__first, __last)
    }

    /// iter_move
    #[inline]
    pub unsafe fn __Cr___iter_move_T_117_0ad1b<T: Copy>(__i: *mut T) -> *mut T { __i }

    #[inline]
    pub unsafe fn __Cr___iter_move_T_117_c7bf3<T: Copy>(
        __i: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    ) -> *mut *mut T {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __Cr___iter_move_T_117_d367d<T: Copy>(__i: __wrap_iter<*mut T>) -> *mut T { __i.op_deref() }

    #[inline]
    pub unsafe fn __Cr___iter_move_T_117_fc217<T: Copy>(__i: reverse_iterator<*mut T>) -> *mut T {
        __i.__Cr_op_deref_const_71233()
    }

    #[inline]
    pub unsafe fn __Cr___iter_move_T_117_3dc09<T: Copy>(__i: reverse_iterator<__wrap_iter<*mut T>>) -> *mut T {
        __i.__Cr_op_deref_const_390b9()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __iter_move_AtomicSlot_ref(__i: AtomicSlot) -> AtomicSlot_Reference { __i.op_deref() }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __iter_move_129<T: Copy>(__i: UnalignedSlot<T>) -> UnalignedSlot_Reference<T> { __i.op_deref() }

    /// iter_swap
    #[inline]
    pub unsafe fn __Cr_iter_swap_T_T_137_4c9b5<T: Copy>(__a: *mut T, __b: *mut T) {
        __Cr_iter_swap_T_T_23_5e72f::<T>(__a, __b);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn iter_swap_StateTransition_ptr_ref(
        __a: *mut RegexpDFA_State_StateTransition,
        __b: *mut RegexpDFA_State_StateTransition,
    ) {
        iter_swap_4a73(__a, __b);
    }

    #[inline]
    pub unsafe fn __Cr_iter_swap_T_T_137_a90ff<T: Copy>(
        __a: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
        __b: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    ) {
        __Cr_iter_swap_T_T_23_054df::<T>(__a, __b);
    }

    #[inline]
    pub unsafe fn __Cr_iter_swap_T_T_137_0f5dd<T: Copy>(__a: __wrap_iter<*mut T>, __b: __wrap_iter<*mut T>) {
        __Cr_iter_swap_T_T_23_d5067::<T>(__a, __b);
    }

    #[inline]
    pub unsafe fn __Cr_iter_swap_T_T_137_6094b<T: Copy, U: Copy>(
        __a: __wrap_iter<*mut pair<T, U>>,
        __b: __wrap_iter<*mut pair<T, U>>,
    ) {
        __Cr_iter_swap_T_T_23_3e1c9::<T, U>(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap___wrap_iter_string_ptr_ref(
        __a: __wrap_iter<*mut basic_string<i8>>,
        __b: __wrap_iter<*mut basic_string<i8>>,
    ) {
        iter_swap___wrap_iter_string_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn __Cr_iter_swap_T_T_137_807f5<T: Copy, U: Copy>(__a: *mut pair<T, U>, __b: *mut pair<T, U>) {
        __Cr_iter_swap_T_T_23_bb119::<T, U>(__a, __b);
    }

    #[inline]
    pub unsafe fn __Cr_iter_swap_T_T_137_b9b1d<T: Copy>(
        __a: *mut pair<basic_string<i8>, *mut T>,
        __b: *mut pair<basic_string<i8>, *mut T>,
    ) {
        __Cr_iter_swap_T_T_23_2014f::<T>(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_string_ptr_ref(__a: *mut basic_string<i8>, __b: *mut basic_string<i8>) {
        iter_swap_string_ptr(__a, __b);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn iter_swap_unique_ptr_WasmCode_ptr_ref(__a: *mut unique_ptr_WasmCode, __b: *mut unique_ptr_WasmCode) {
        iter_swap_3e40(__a, __b);
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn iter_swap_vector_usize_ptr_ref(
        __a: *mut vector_ElementOfImplCorpusType,
        __b: *mut vector_ElementOfImplCorpusType,
    ) {
        iter_swap_vector_usize_ptr_b06f(__a, __b);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn iter_swap_SharedFunctionInfoAndCount_ptr_ref(
        __a: *mut SharedFunctionInfoAndCount,
        __b: *mut SharedFunctionInfoAndCount,
    ) {
        iter_swap_aba3(__a, __b);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn iter_swap_AtomicSlot_ref(__a: AtomicSlot, __b: AtomicSlot) {
        iter_swap_AtomicSlot_AtomicSlot(__a, __b);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn iter_swap_BreakLocation_ptr_ref(__a: *mut BreakLocation, __b: *mut BreakLocation) {
        iter_swap_43df(__a, __b);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_iter_swap_T_T_137_ec7a1<T: Copy>(__a: UnalignedSlot<T>, __b: UnalignedSlot<T>) {
        __Cr_iter_swap_T_T_23_e5445::<T>(__a, __b);
    }

    /// next
    #[inline]
    pub unsafe fn next<_Iterator: Copy>(p1: _Iterator, __last: _Iterator) -> _Iterator { __last }

    #[inline]
    pub unsafe fn __Cr_next_T_isize_149_e1aa5<T: Copy>(__it: *mut T, __n: isize) -> *mut T {
        __Cr_next_T_isize_28_ca4eb::<T>(__it, __n)
    }

    #[inline]
    pub unsafe fn __Cr_next_T_isize_149_bf97d<T: Copy>(__it: *const T, __n: isize) -> *const T {
        __Cr_next_T_isize_28_92ef5::<T>(__it, __n)
    }

    #[inline]
    pub unsafe fn __Cr_next_T_isize_149_dfadb<T: Copy>(
        __it: __wrap_iter<*const T>,
        __n: isize,
    ) -> __wrap_iter<*const T> {
        __Cr_next_T_isize_28_0b063::<T>(__it, __n)
    }

    #[inline]
    pub unsafe fn __Cr_next_T_isize_149_f965f<T: Copy>(__it: __wrap_iter<*mut T>, __n: isize) -> __wrap_iter<*mut T> {
        __Cr_next_T_isize_28_989f9::<T>(__it, __n)
    }

    /// prev
    #[inline]
    pub unsafe fn __Cr_prev_T_isize_156_0ec8b<T: Copy>(__iter: *mut T, __n: isize) -> *mut T {
        __Cr_prev_T_isize_32_6e16b::<T>(__iter, __n)
    }

    #[inline]
    pub unsafe fn __Cr_prev_T_isize_156_a856b<T: Copy>(__iter: __wrap_iter<*mut T>, __n: isize) -> __wrap_iter<*mut T> {
        __Cr_prev_T_isize_32_fc787::<T>(__iter, __n)
    }

    #[inline]
    pub unsafe fn __advance_to<_Iter: Copy>(__first: *mut _Iter, __last: _Iter) { *__first = __last; }
}
