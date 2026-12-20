//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_unique_ptr_ObjectProperty;
use crate::lib::string::string;

impl rt::Destroy for pair<string, vector_unique_ptr_ObjectProperty> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, vector_unique_ptr_ObjectProperty>) {
        pair::<string, vector_unique_ptr_ObjectProperty>::__Cr_dtor_c3a55(this)
    }
}

impl pair<string, vector_unique_ptr_ObjectProperty> {
    #[inline]
    pub unsafe fn __Cr_dtor_c3a55(this: *mut Self) {
        vector_unique_ptr_ObjectProperty::__Cr_dtor_fd458(&raw mut (*this).second);
        string::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_string_0b38(this: *mut Self, __u1: *mut string, __u2: *mut vector_unique_ptr_ObjectProperty) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = vector_unique_ptr_ObjectProperty::__Cr_new_T_8c437(__u2);
    }
}
