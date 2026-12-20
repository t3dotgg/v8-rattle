// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::samples::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_DefaultPlatform_7fc4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4e5c {
    pub _empty: u8,
}

impl pointer_traits_4e5c {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_DefaultPlatform_7fc4,
    ) -> *mut __shared_ptr_emplace_DefaultPlatform_7fc4 {
        __r
    }
}

#[inline]
pub unsafe fn __to_address_6aae(
    __p: *mut __shared_ptr_emplace_DefaultPlatform_7fc4,
) -> *mut __shared_ptr_emplace_DefaultPlatform_7fc4 {
    __p
}
