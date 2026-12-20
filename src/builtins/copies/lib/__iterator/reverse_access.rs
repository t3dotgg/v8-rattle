// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_access.h

use crate::src::builtins::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_b256, reverse_iterator_const_Register_ptr, reverse_iterator_const_XMMRegister_ptr,
};
use crate::src::builtins::copies::src::codegen::reglist_base::RegListBase_XMMRegister_ReverseIterator;
use crate::src::codegen::reglist_base::RegListBase_XMMRegister;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::copies::lib::__vector::vector::vector_pair_const_i8_ptr_i32;
use crate::src::copies::lib::initializer_list::initializer_list_Register;

#[inline]
pub unsafe fn rbegin_const_Register_6(__array: *const [Register; 6]) -> reverse_iterator_const_Register_ptr {
    reverse_iterator_const_Register_ptr::new((__array as *const Register).add(6))
}

#[inline]
pub unsafe fn rbegin_const_XMMRegister_6(__array: *const [XMMRegister; 6]) -> reverse_iterator_const_XMMRegister_ptr {
    reverse_iterator_const_XMMRegister_ptr::new((__array as *const XMMRegister).add(6))
}

#[inline]
pub unsafe fn rend_const_Register_6(__array: *const [Register; 6]) -> reverse_iterator_const_Register_ptr {
    reverse_iterator_const_Register_ptr::new(__array as *const Register)
}

#[inline]
pub unsafe fn rend_const_XMMRegister_6(__array: *const [XMMRegister; 6]) -> reverse_iterator_const_XMMRegister_ptr {
    reverse_iterator_const_XMMRegister_ptr::new(__array as *const XMMRegister)
}

#[inline]
pub unsafe fn rbegin_Register(__il: initializer_list_Register) -> reverse_iterator_const_Register_ptr {
    reverse_iterator_const_Register_ptr::new(__il.end())
}

#[inline]
pub unsafe fn rend_Register(__il: initializer_list_Register) -> reverse_iterator_const_Register_ptr {
    reverse_iterator_const_Register_ptr::new(__il.begin())
}

#[inline]
pub unsafe fn rbegin_vector_pair_const_i8_ptr_i32(__c: *const vector_pair_const_i8_ptr_i32) -> reverse_iterator_b256 {
    vector_pair_const_i8_ptr_i32::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_RegListBase_XMMRegister(__c: RegListBase_XMMRegister) -> RegListBase_XMMRegister_ReverseIterator {
    __c.rbegin()
}

#[inline]
pub unsafe fn rend_vector_pair_const_i8_ptr_i32(__c: *const vector_pair_const_i8_ptr_i32) -> reverse_iterator_b256 {
    vector_pair_const_i8_ptr_i32::rend(__c)
}

#[inline]
pub unsafe fn rend_RegListBase_XMMRegister(__c: RegListBase_XMMRegister) -> RegListBase_XMMRegister_ReverseIterator {
    __c.rend()
}
