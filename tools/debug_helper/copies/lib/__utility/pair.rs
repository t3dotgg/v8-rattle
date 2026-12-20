//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::string::string;
use crate::tools::debug_helper::copies::lib::__vector::vector::vector_unique_ptr_ObjectProperty;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_5a2e {
    pub first: string,
    pub second: vector_unique_ptr_ObjectProperty,
}

impl rt::Destroy for pair_string_5a2e {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_5a2e) { pair_string_5a2e::dtor(this) }
}

impl pair_string_5a2e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_ObjectProperty::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_string_0b38(this: *mut Self, __u1: *mut string, __u2: *mut vector_unique_ptr_ObjectProperty) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = vector_unique_ptr_ObjectProperty::new_vector_unique_ptr_ObjectProperty_ref(__u2);
    }
}
