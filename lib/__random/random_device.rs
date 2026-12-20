//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__random/random_device.h

use crate::imports::{__Cr_ctor_string_ref, __Cr_dtor_e9b89};
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::basic_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct random_device {
    pub __f_: i32,
}

impl rt::Destroy for random_device {
    #[inline(always)]
    unsafe fn destroy(this: *mut random_device) { __Cr_dtor_e9b89(this) }
}

impl random_device {
    // constructors

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"/dev/urandom".as_ptr(), rt::zeroed!(allocator<i8>));
            __Cr_ctor_string_ref(this, t_1.live());
        }
    }
}
