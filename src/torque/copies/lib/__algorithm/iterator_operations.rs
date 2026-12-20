//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::string::string;
use crate::src::torque::copies::lib::__algorithm::iter_swap::{
    iter_swap_4c97, iter_swap_730a, iter_swap_a256, iter_swap_aeb4, iter_swap_c25f, iter_swap_string_ptr_string_ptr,
};
use crate::src::torque::copies::lib::__iterator::advance::advance_696b;
use crate::src::torque::copies::lib::__iterator::distance::distance___wrap_iter_ExternMacro_ptr_ptr;
use crate::src::torque::copies::lib::__iterator::next::next_95b3;
use crate::src::torque::copies::lib::__iterator::prev::prev_32b1;
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_ExternMacro_ptr_ptr, reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_AggregateType_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr, __wrap_iter_Item_ptr_ptr,
};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::instructions::Instruction;
use crate::src::torque::types::{Field, ObjectSlotKind, TypeChecker, VisitResult};

impl _IterOps__ClassicAlgPolicy {
    // advance
    #[inline]
    pub unsafe fn advance_c878(__iter: *mut __wrap_iter_ExternMacro_ptr_ptr, __count: isize) {
        advance_696b(__iter, __count);
    }

    // distance
    #[inline]
    pub unsafe fn distance___wrap_iter_ExternMacro_ptr_ptr(
        __first: __wrap_iter_ExternMacro_ptr_ptr,
        __last: __wrap_iter_ExternMacro_ptr_ptr,
    ) -> isize {
        distance___wrap_iter_ExternMacro_ptr_ptr(__first, __last)
    }

    // iter_move
    #[inline]
    pub unsafe fn __iter_move_ExternMacro_ptr_ptr_ref_0(__i: *mut *const ExternMacro) -> *mut *const ExternMacro { __i }

    #[inline]
    pub unsafe fn __iter_move_f1c3(__i: __wrap_iter_ExternMacro_ptr_ptr) -> *mut *const ExternMacro { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_5713(__i: reverse_iterator_ExternMacro_ptr_ptr) -> *mut *const ExternMacro {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_8e7d(__i: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr) -> *mut *const ExternMacro {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __Cr___iter_move_string_ptr_ref_0_string_ptr_ref_117_b7a65(__i: *mut string) -> *mut string { __i }

    #[inline]
    pub unsafe fn __Cr___iter_move_string_ptr_0_string_ptr_ref_117_e3516(__i: *mut string) -> *mut string { __i }

    #[inline]
    pub unsafe fn __iter_move_Field_ptr_ref_0(__i: *mut Field) -> *mut Field { __i }

    #[inline]
    pub unsafe fn __iter_move_Instruction_ptr_ref_0(__i: *mut Instruction) -> *mut Instruction { __i }

    #[inline]
    pub unsafe fn __iter_move_ObjectSlotKind_ptr_ref_0(__i: *mut ObjectSlotKind) -> *mut ObjectSlotKind { __i }

    #[inline]
    pub unsafe fn __iter_move_ObjectSlotKind_ptr_0(__i: *mut ObjectSlotKind) -> *mut ObjectSlotKind { __i }

    #[inline]
    pub unsafe fn __iter_move_TypeChecker_ptr_ref_0(__i: *mut TypeChecker) -> *mut TypeChecker { __i }

    #[inline]
    pub unsafe fn __iter_move_VisitResult_ptr_ref_0(__i: *mut VisitResult) -> *mut VisitResult { __i }

    // iter_swap
    #[inline]
    pub unsafe fn iter_swap_75be(__a: __wrap_iter_AggregateType_ptr_ptr, __b: __wrap_iter_AggregateType_ptr_ptr) {
        iter_swap_c25f(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_e28f(__a: __wrap_iter_ExternMacro_ptr_ptr, __b: __wrap_iter_ExternMacro_ptr_ptr) {
        iter_swap_aeb4(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_cba1(__a: __wrap_iter_Item_ptr_ptr, __b: __wrap_iter_Item_ptr_ptr) {
        iter_swap_a256(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_bd62(__a: __wrap_iter_string_ptr, __b: __wrap_iter_string_ptr) { iter_swap_4c97(__a, __b); }

    #[inline]
    pub unsafe fn __Cr_iter_swap_string_ptr_ref_string_ptr_ref_string_ptr_ref_string_ptr_ref_137_29873(
        __a: *mut string,
        __b: *mut string,
    ) {
        iter_swap_string_ptr_string_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn __Cr_iter_swap_string_ptr_ref_string_ptr_string_ptr_ref_string_ptr_ref_137_6ac29(
        __a: *mut string,
        __b: *mut string,
    ) {
        iter_swap_string_ptr_string_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_1e5d(__a: *mut ObjectSlotKind, __b: *mut ObjectSlotKind) { iter_swap_730a(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_eac9(__a: *mut ObjectSlotKind, __b: *mut ObjectSlotKind) { iter_swap_730a(__a, __b); }

    // next
    #[inline]
    pub unsafe fn next___wrap_iter_ExternMacro_ptr_ptr(
        p1: __wrap_iter_ExternMacro_ptr_ptr,
        __last: __wrap_iter_ExternMacro_ptr_ptr,
    ) -> __wrap_iter_ExternMacro_ptr_ptr {
        __last
    }

    #[inline]
    pub unsafe fn __Cr_next_string_ptr_string_ptr_string_ptr_143_6a372(
        p1: *mut string,
        __last: *mut string,
    ) -> *mut string {
        __last
    }

    #[inline]
    pub unsafe fn next_Field_ptr(p1: *mut Field, __last: *mut Field) -> *mut Field { __last }

    #[inline]
    pub unsafe fn next_Instruction_ptr(p1: *mut Instruction, __last: *mut Instruction) -> *mut Instruction { __last }

    #[inline]
    pub unsafe fn next_ObjectSlotKind_ptr(p1: *mut ObjectSlotKind, __last: *mut ObjectSlotKind) -> *mut ObjectSlotKind {
        __last
    }

    #[inline]
    pub unsafe fn next_TypeChecker_ptr(p1: *mut TypeChecker, __last: *mut TypeChecker) -> *mut TypeChecker { __last }

    #[inline]
    pub unsafe fn next_VisitResult_ptr(p1: *mut VisitResult, __last: *mut VisitResult) -> *mut VisitResult { __last }

    #[inline]
    pub unsafe fn next_5119(__it: __wrap_iter_ExternMacro_ptr_ptr, __n: isize) -> __wrap_iter_ExternMacro_ptr_ptr {
        next_95b3(__it, __n)
    }

    // prev
    #[inline]
    pub unsafe fn prev_372f(__iter: __wrap_iter_ExternMacro_ptr_ptr, __n: isize) -> __wrap_iter_ExternMacro_ptr_ptr {
        prev_32b1(__iter, __n)
    }
}
