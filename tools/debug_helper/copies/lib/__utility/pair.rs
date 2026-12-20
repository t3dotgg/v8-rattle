//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::__utility::pair::pair_string_5a2e;
use crate::lib::__vector::vector::vector_unique_ptr_ObjectProperty;
use crate::lib::string::basic_string;

impl rt::Destroy for pair_string_5a2e {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_5a2e) { pair_string_5a2e::__Cr_dtor_c3a55(this) }
}

impl pair_string_5a2e {
    #[inline]
    pub unsafe fn __Cr_dtor_c3a55(this: *mut Self) {
        vector_unique_ptr_ObjectProperty::__Cr_dtor_fd458(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_string_0b38(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut vector_unique_ptr_ObjectProperty,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = vector_unique_ptr_ObjectProperty::__Cr_new_T_8c437(__u2);
    }
}
