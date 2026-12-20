// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/common.h

use crate::imports::__libcpp_verbose_abort_ade8d;
use crate::lib::__exception::exception::exception;
#[cfg(feature = "torque_base")]
use crate::imports::{bad_optional_access_VTABLE, std__dtor_ce64a};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_optional_access {
    pub base: exception,
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for bad_optional_access {
    #[inline(always)]
    unsafe fn destroy(this: *mut bad_optional_access) { std__dtor_ce64a(this) }
}

impl bad_optional_access {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: exception::new() };
        this.base.vptr = (bad_optional_access_VTABLE.p() as *const usize).add(2) as *const rt::Table;
        this
    }
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __Cr___throw_bad_optional_access_67af3() -> ! {
    let thrown_1 = rt::exception::<bad_optional_access>();
    *thrown_1 = bad_optional_access::new();
    rt::throw(thrown_1, &[rt::Kind(c"St19bad_optional_access", 0), rt::Kind(c"St9exception", 0)]);
    rt::uncaught()
}

#[inline]
pub unsafe fn __Cr___throw_bad_optional_access_57131() -> ! {
    __libcpp_verbose_abort_ade8d(c"bad_optional_access was thrown in -fno-exceptions mode".as_ptr())
}
