//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iter_swap.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_string_ptr;
use crate::lib::string::{string, swap_i8_char_traits_i8_allocator_i8};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_AggregateType_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr, __wrap_iter_Item_ptr_ptr,
};
use crate::src::torque::copies::lib::__utility::swap::{
    swap_ObjectSlotKind, swap_const_AggregateType_ptr, swap_const_ExternMacro_ptr, swap_const_Item_ptr,
};
use crate::src::torque::types::ObjectSlotKind;

#[inline]
pub unsafe fn iter_swap_c25f(__a: __wrap_iter_AggregateType_ptr_ptr, __b: __wrap_iter_AggregateType_ptr_ptr) {
    swap_const_AggregateType_ptr(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_aeb4(__a: __wrap_iter_ExternMacro_ptr_ptr, __b: __wrap_iter_ExternMacro_ptr_ptr) {
    swap_const_ExternMacro_ptr(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_a256(__a: __wrap_iter_Item_ptr_ptr, __b: __wrap_iter_Item_ptr_ptr) {
    swap_const_Item_ptr(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_4c97(__a: __wrap_iter_string_ptr, __b: __wrap_iter_string_ptr) {
    swap_i8_char_traits_i8_allocator_i8(__a.__Cr_op_deref_const_bbf0b(), __b.__Cr_op_deref_const_bbf0b());
}

#[inline]
pub unsafe fn iter_swap_string_ptr_string_ptr(__a: *mut string, __b: *mut string) {
    swap_i8_char_traits_i8_allocator_i8(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_730a(__a: *mut ObjectSlotKind, __b: *mut ObjectSlotKind) { swap_ObjectSlotKind(__a, __b); }
