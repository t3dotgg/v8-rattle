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

use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__vector::vector::vector_string;
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator___wrap_iter_const_Type_ptr_ptr, reverse_iterator___wrap_iter_const_string_ptr,
    reverse_iterator_b9e7,
};
use crate::src::torque::copies::lib::__vector::vector::vector_const_Type_ptr;
use crate::src::torque::copies::lib::map::map_string_Symbol;

#[inline]
pub unsafe fn rbegin_map_string_Symbol(__c: *mut map_string_Symbol) -> reverse_iterator_b9e7 {
    map_string_Symbol::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_vector_string(__c: *mut vector_string) -> reverse_iterator___wrap_iter_string_ptr {
    vector_string::__Cr_rbegin_d3c3d(__c)
}

#[inline]
pub unsafe fn rbegin_vector_const_Type_ptr(
    __c: *const vector_const_Type_ptr,
) -> reverse_iterator___wrap_iter_const_Type_ptr_ptr {
    vector_const_Type_ptr::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_vector_string_57(__c: *const vector_string) -> reverse_iterator___wrap_iter_const_string_ptr {
    vector_string::rbegin_const(__c)
}

#[inline]
pub unsafe fn rend_map_string_Symbol(__c: *mut map_string_Symbol) -> reverse_iterator_b9e7 {
    map_string_Symbol::rend(__c)
}

#[inline]
pub unsafe fn rend_vector_string(__c: *mut vector_string) -> reverse_iterator___wrap_iter_string_ptr {
    vector_string::rend(__c)
}

#[inline]
pub unsafe fn rend_vector_const_Type_ptr(
    __c: *const vector_const_Type_ptr,
) -> reverse_iterator___wrap_iter_const_Type_ptr_ptr {
    vector_const_Type_ptr::rend(__c)
}

#[inline]
pub unsafe fn rend_vector_string_71(__c: *const vector_string) -> reverse_iterator___wrap_iter_const_string_ptr {
    vector_string::rend_const(__c)
}
